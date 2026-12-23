//! `sprites/<name>.toml`: Bögen, ihre Bewegungen und Figuren aus Teilen an Knochen. Was zur Wahl steht, sagt die Datei
//! selbst: Knochen und Bewegungen. Dazu ein Regler, der die Figur im Bild an einer Stelle der Bewegung anhält.
use super::{
    kinds::{Kind, part},
    list::{Entry, full, quoted},
    words::keep,
};
use crate::{
    editor::Cx,
    inspector::{
        hints::Hint::{self, *},
        names,
        schema::Field,
        slide::Slide,
    },
    theme::{self, icons, widgets},
};
use egui::{Id, Ui};
use skald_edit::{Info, Project, Value, json};
use std::{collections::BTreeSet, sync::Mutex};

pub const FIGURE: Kind = Kind {
    at: "sprites/",
    title: "Sprites",
    icon: icons::PERSON_ARMS_SPREAD,
    page: "2d",
    parts: &[
        part("", "2d#sprites/<name>.toml"),
        part("[clip.*]", "2d#clip.x"),
        part("[bone.*]", "2d#bone.x"),
        part("[part.*]", "2d#part.x"),
        part("[reach.*]", "2d#reach.x"),
        part("[motion.*]", "2d#motion.x"),
    ],
    own: None,
};

/// Eine Stelle an der Figur oder im Bild, in Punkten
const SPOT: Hint = Maybe(&Step(0.25, ""), "[0, 0]");
/// Ganze Punkte im Bild
const RECT: Hint = Maybe(&Whole(&Step(1.0, ""), 0), "[0, 0, 16, 16]");
const CELL: Hint = Maybe(&Whole(&Step(1.0, ""), 1), "[32, 32]");
const NINE: Hint = Maybe(&Whole(&Step(1.0, ""), 0), "[4, 4, 4, 4]");
/// Auch für Kacheln
pub const RELIEF: Hint = Maybe(&Free, r#"{ "bevel": 3, "depth": 1, "detail": 0.5 }"#);
const TURN: Hint = Maybe(&Curve(&["second", "degrees"], &[[0.0, 0.0], [0.5, 10.0]]), "[[0, 0], [0.5, 10]]");
const MOVE: Hint = Maybe(&Points(&["second", "to the right", "up"]), "[[0, 0, 0]]");
const GROW: Hint = Maybe(&Points(&["second", "width", "height"]), "[[0, 1, 1]]");
/// Tabellen einer Bewegung mit einem Eintrag je Knochen
const TABLES: [(&str, Hint, &str); 3] = [
    ("turn", TURN, "Second and degrees against the standing figure, counter-clockwise"),
    ("move", MOVE, "Second, points to the right and up. What hangs on the bone comes along"),
    ("grow", GROW, "Second, width and height, 1 is as painted. What hangs on the bone comes along"),
];

/// Was in dieser Datei einen Namen hat
#[derive(Default)]
struct Names {
    bones: Vec<String>,
    /// Bewegungen, gemalte und solche aus Knochen
    moves: Vec<String>,
}
impl Names {
    fn read(p: &Project, file: &str) -> Self {
        let mut n = Self::default();
        for i in p.list(file) {
            let to = match i.key.as_str() {
                "bone" => &mut n.bones,
                "clip" | "motion" => &mut n.moves,
                _ => continue,
            };
            to.extend(p.values(i.id).and_then(|v| v.as_object()).into_iter().flatten().map(|(k, _)| k.clone()));
        }
        n
    }
}
/// Eine Auswahl, die es nur einmal gibt und die bleibt. Leer steht vorn: nichts davon
fn one_of(all: &[String]) -> Hint {
    static ALL: Mutex<BTreeSet<&'static [&'static str]>> = Mutex::new(BTreeSet::new());
    let new: Vec<&'static str> = [""].into_iter().chain(all.iter().map(|t| keep(t))).collect();
    let mut have = ALL.lock().unwrap();
    if let Some(old) = have.get(&new[..]) {
        return Choice(*old);
    }
    let new: &'static [&'static str] = new.leak();
    have.insert(new);
    Choice(new)
}

/// Die Felder aus der Anleitung um das ergänzen, was nur diese Datei weiß. `at`: Weg der Tabelle im Stück `i`
pub fn refine(p: &Project, i: &Info, at: &str, out: &mut Vec<Field>) {
    if !i.file.starts_with(FIGURE.at) {
        return;
    }
    let all = Names::read(p, &i.file);
    let whole = full(&i.key, at);
    let sort = whole.split('.').next().unwrap_or_default();
    for f in out.iter_mut() {
        let key = f.path.strip_prefix(at).unwrap_or(&f.path).trim_start_matches('.');
        f.hint = match (sort, key) {
            ("bone", "on") | ("part", "bone") | ("reach", "goal") => one_of(&all.bones),
            ("clip" | "motion", "next") | ("", "start") => one_of(&all.moves),
            ("bone", "at" | "to") | ("part", "pin") | ("", "foot") => SPOT,
            ("part", "rect") => RECT,
            ("", "cell") => CELL,
            ("", "nine") => NINE,
            ("", "relief") => RELIEF,
            ("bone", "loose") => Range(0.0, 1.0, ""),
            ("part", "angle") => Range(-180.0, 180.0, "°"),
            ("reach", "bones") => Words,
            ("motion", "secs") => Maybe(&Step(0.01, " s"), "1"),
            _ => f.hint,
        };
    }
    if sort == "motion" && !at.is_empty() {
        moving(at, &all, out);
    }
}
/// Je Knochen eine Zeile, auch wenn ihn die Bewegung noch nicht nennt
fn moving(at: &str, all: &Names, out: &mut Vec<Field>) {
    for (table, hint, help) in TABLES {
        let below = full(at, table);
        // Eine leere Tabelle steht sonst als Text da
        out.retain(|f| f.path != below);
        for b in &all.bones {
            let path = full(&below, &quoted(b));
            if let Some(f) = out.iter_mut().find(|f| f.path == path) {
                (f.hint, f.help) = (hint, help);
                continue;
            }
            let (title, section) = (names::plain(&quoted(b)), keep(&names::plain(table)));
            let (default, part) = (Value::Null, Some(below.clone()));
            out.push(Field { path, title, section, part, shown: default.clone(), default, help, hint });
        }
    }
    let place = |f: &Field| {
        let key = f.path.strip_prefix(at).unwrap_or_default().trim_start_matches('.');
        let (table, bone) = key.split_once('.')?;
        let table = TABLES.iter().position(|t| t.0 == table)?;
        Some((table, all.bones.iter().position(|b| quoted(b) == bone)))
    };
    out.sort_by_key(place);
}
/// Womit eine neue Tabelle anfängt, damit die Figur sofort weiter zu lesen ist. `None`: wie überall sonst
pub fn begin(p: &Project, file: &str, key: &str) -> Option<Value> {
    if !file.starts_with(FIGURE.at) {
        return None;
    }
    let all = Names::read(p, file);
    let first = all.bones.first();
    Some(match key {
        "bone.*" => match first {
            Some(b) => json!({ "on": b, "at": [0, 16], "to": [0, 24] }),
            None => json!({ "at": [0, 8], "to": [0, 16] }),
        },
        "part.*" => json!({ "rect": [0, 0, 16, 16] }),
        "reach.*" => json!({ "bones": [first?] }),
        "motion.*" => json!({ "secs": 1 }),
        "clip.*" => json!({ "frames": "0" }),
        _ => return None,
    })
}

/// Was der Regler gerade zeigt
#[derive(Clone)]
struct Held {
    file: String,
    motion: String,
    at: f32,
    run: bool,
}
fn pose(cx: &mut Cx, file: &str, motion: &str, at: f32) {
    if let Some(l) = &cx.live {
        l.game.world.borrow_mut().pose2(file, motion, at);
        cx.ed.sync.posed = true;
    }
}
/// Über den Feldern einer Bewegung: die Figuren der Szene an dieser Stelle zeigen. Die Szene selbst bleibt, wie sie ist
pub fn preview(ui: &mut Ui, cx: &mut Cx, e: &Entry, file: &str) {
    let id = Id::unique("figure preview");
    let old: Option<Held> = ui.data(|d| d.get_temp(id));
    let still = !cx.ed.play.on();
    let on = still
        && e.group == "motion"
        && file.starts_with(FIGURE.at)
        && cx.live.as_ref().is_some_and(|l| l.game.world.borrow().wears2(file));
    let (same, other): (Option<Held>, Option<Held>) = match old {
        Some(h) if on && h.file == file && h.motion == e.title => (Some(h), None),
        h => (None, h),
    };
    if let Some(h) = other {
        // Weiter zu etwas anderem: Alle stehen wieder da wie am Anfang
        ui.data_mut(|d| d.remove::<Held>(id));
        if still {
            pose(cx, &h.file, "", 0.0);
        }
    }
    let secs = cx.ed.docs.p.get(e.id, &full(&e.at, "secs")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    if !on || secs <= 0.0 {
        return;
    }
    let new = same.is_none();
    let mut h = same.unwrap_or_else(|| Held { file: file.into(), motion: e.title.clone(), at: 0.0, run: false });
    let mut moved = new;
    ui.horizontal(|ui| {
        let (icon, tip) =
            if h.run { (icons::PAUSE, "Hold it here") } else { (icons::PLAY, "Play it in the picture, over and over") };
        if widgets::mini(ui, icon, tip).clicked() {
            h.run = !h.run;
        }
        ui.label(egui::RichText::new("In the picture").size(12.0).color(theme::WEAK));
        let slide = Slide { lo: 0.0, hi: secs as f64, log: false, unit: " s", mixed: false };
        if let Some(t) = slide.ui(ui, h.at as f64) {
            (h.at, h.run, moved) = (t as f32, false, true);
        }
    });
    if h.run {
        h.at = (h.at + ui.input(|i| i.stable_dt).min(0.1)) % secs;
        moved = true;
        ui.ctx().request_repaint();
    }
    if moved {
        pose(cx, &h.file, &h.motion, h.at.min(secs));
    }
    ui.data_mut(|d| d.insert_temp(id, h));
}

#[cfg(test)]
mod tests {
    use super::{super::fields::fields, *};
    const FILE: &str = "sprites/knochen/knight.toml";
    fn knight() -> Project {
        let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../games/labor");
        let mut p = Project::new(game);
        p.open(FILE).unwrap();
        p
    }
    /// Alle Felder von `[bone.head]`
    fn of(p: &Project, sort: &str, name: &str) -> Vec<Field> {
        let has = |i: &Info| i.key == sort && p.get(i.id, name).is_some();
        let i = p.list(FILE).into_iter().find(has).unwrap();
        fields(p, &i, name)
    }
    fn find<'a>(all: &'a [Field], path: &str) -> &'a Field {
        all.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path} is missing"))
    }
    #[test]
    fn a_figure_offers_its_own_bones_and_motions() {
        let p = knight();
        let head = of(&p, "bone", "head");
        assert!(matches!(find(&head, "head.on").hint, Choice(c) if c[0].is_empty() && c.contains(&"arm_l")));
        assert_eq!(find(&head, "head.at").hint, SPOT);
        let walk = of(&p, "motion", "walk");
        assert!(matches!(find(&walk, "walk.next").hint, Choice(c) if c.contains(&"slash") && !c.contains(&"head")));
        assert_eq!(find(&walk, "walk.ease").hint, Choice(keep_all(&["smooth", "linear", "step"])));
        assert_eq!(find(&of(&p, "reach", "arm_l"), "arm_l.bend").hint, Choice(keep_all(&["front", "back"])));
    }
    fn keep_all(all: &[&str]) -> &'static [&'static str] {
        all.iter().map(|t| keep(t)).collect::<Vec<_>>().leak()
    }
    #[test]
    fn every_bone_can_be_moved_in_a_motion() {
        let p = knight();
        let walk = of(&p, "motion", "walk");
        let turned = |b: &str| find(&walk, &format!("walk.turn.{b}"));
        // Steht da, und steht noch nicht da
        assert_eq!((turned("thigh_r").hint, turned("cape").hint), (TURN, TURN));
        assert_eq!((turned("cape").section, turned("thigh_r").section), ("Turn", "Turn"));
        assert_eq!(turned("cape").part.as_deref(), Some("walk.turn"));
        assert_eq!(find(&walk, "walk.move.body").hint, MOVE);
        let bones = Names::read(&p, FILE).bones.len();
        assert_eq!(walk.iter().filter(|f| f.section == "Grow").count(), bones);
    }
    #[test]
    fn new_tables_begin_with_what_the_engine_needs() {
        let p = knight();
        let new = |k: &str| begin(&p, FILE, k);
        assert_eq!(new("part.*"), Some(json!({ "rect": [0, 0, 16, 16] })));
        assert!(new("bone.*").unwrap()["on"].is_string() && new("reach.*").unwrap()["bones"][0].is_string());
        assert_eq!((new("own"), begin(&p, "sound.toml", "bus.*")), (None, None));
    }
}
