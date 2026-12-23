//! Teilen, zusammenfassen, in Form bringen, Dinge mit Worten finden. Die Welt bleibt dabei dieselbe.
mod hilfe;

use hilfe::{Place, world};
use skald_edit::{Project, json};
use std::fmt::Write;

/// Felsen in zwei Sorten durcheinander, auf denen Moos wächst, dazu Kisten und Lampen
fn long() -> String {
    let mut t =
        "height = \"\"\n[env]\nfog = 0.1\n[[scatter]]\nmodels = [\"moos\"]\non = [\"fels\"]\ncount = 3\n".to_string();
    for i in 0..40 {
        let solid = if i % 7 < 3 { "collider = { shape = \"mesh\" }\n" } else { "" };
        write!(t, "[[entity]]\nmodel = \"fels{}\"\npos = [{i}, 0, 1.50]\ntags = [\"fels\"]\n{solid}", i % 3).unwrap();
        write!(t, "[[entity]]\nmodel = \"kiste\"\npos = [{i}, 1, 0]\nrot = [{}, 0, 0]\nsnow = -1\n", i * 9).unwrap();
        write!(t, "[[light]]\npos = [{i}, 3, 0]\n").unwrap();
    }
    t + "[[entity]]\nname = \"held\"\nmodel = \"mann\"\n"
}
/// Alle Felsen in der Reihenfolge, in der sie entstehen: Danach richtet sich, wo das Moos wächst
fn rocks(g: &Place) -> Vec<f32> {
    let s = skald_core::scene::SceneDesc::load(&g.assets(), "s").unwrap();
    let one = s.entity.iter().filter(|e| e.tags == ["fels"]).map(|e| e.pos.x);
    let rows = s.place.iter().filter(|p| p.base.tags == ["fels"]).flat_map(|p| p.rows.iter().map(|r| r.pos.x));
    one.chain(rows).collect()
}

#[test]
fn a_long_scene_becomes_many_files() {
    let g = Place::new("teilen", &[("scenes/s.toml", &long())]);
    let (before, order) = (world(&g.assets(), "s"), rocks(&g));
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    let files = p.split("s", 70).unwrap();
    let names: Vec<_> = files.iter().map(|f| f.file.as_str()).collect();
    let want = ["fels", "fels_2", "lights", "lights_2", "things"].map(|n| format!("scenes/s/{n}.toml"));
    assert_eq!((names[0], &names[1..]), ("scenes/s.toml", &want.each_ref().map(|n| n.as_str())[..]));
    assert!(files.iter().all(|f| f.lines <= 70), "{files:?}");
    assert_eq!(files.iter().map(|f| f.rows).sum::<usize>(), 80);
    p.save().unwrap();
    assert_eq!(world(&g.assets(), "s"), before);
    assert_eq!(rocks(&g), order);
    // Noch einmal ändert nichts, und ein Schritt zurück holt alles wieder
    p.split("s", 70).unwrap();
    assert!(!p.is_dirty());
    p.undo();
    p.save().unwrap();
    assert_eq!(g.read("scenes/s.toml"), long());
    assert!(!g.game().join("scenes/s/fels.toml").exists());
    p.redo();
    p.save().unwrap();
    assert_eq!(world(&g.assets(), "s"), before);
}
#[test]
fn headings_become_files() {
    let part = |n: &str| format!("[[entity]]\nmodel = \"{n}\"\nname = \"{n}\"\npos = [1, 2, 3]\nglow = 3\n");
    let t = format!(
        "[env]\nfog = 0.1\n\n# ------ Mühle, Tor\n\n{}{}\n# ------ Lager\n{}{}\n# ------ Lager: Kram\n{}{}{}",
        part("a"),
        part("b"),
        part("c"),
        part("d"),
        part("e"),
        part("f"),
        part("g")
    );
    let g = Place::new("abschnitte", &[("scenes/s.toml", &t)]);
    let before = world(&g.assets(), "s");
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    p.split("s", 24).unwrap();
    p.save().unwrap();
    assert_eq!(world(&g.assets(), "s"), before);
    assert_eq!(g.read("scenes/s.toml"), "[env]\nfog = 0.1\n\n");
    assert!(g.read("scenes/s/muehle.toml").starts_with("# ------ Mühle, Tor\n\n[[entity]]"));
    assert!(g.read("scenes/s/lager_kram.toml").contains("name = \"e\""));
}
#[test]
fn format_is_done_after_once() {
    let t =
        "[env]\nfog = 0.1\nsnowfall = 0.5\n[[entity]]\npos = [1, 0, 0]\nscale = 1\nmodel = \"a\"\nname = \"x\"\n\n\n";
    let g = Place::new("form", &[("scenes/s.toml", t)]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    p.format("scenes/s.toml").unwrap();
    let once = p.text("scenes/s.toml").unwrap();
    assert_eq!(once, "[env]\nfog = 0.1\n\n[[entity]]\nname = \"x\"\nmodel = \"a\"\npos = [1, 0, 0]\n");
    p.format("scenes/s.toml").unwrap();
    assert_eq!(p.text("scenes/s.toml").unwrap(), once);
}
/// `remember`, `[sky]`, `[weather]` mit eigenen Lagen und das Gesicht einer Figur
#[test]
fn head_tables_keep_their_meaning() {
    let t = "remember = false\nheight = \"\"\n\n[sky]\nlatitude = 47   # wie hier\n\n\
             # Lagen\n[weather]\nstate = \"storm\"\npace = 1\n[weather.states.storm]\nbase = \"storm\"\nwind = 9\n\n";
    let man = "model = \"mann\"\nface = \"alt\"   # aus faces/\n";
    let scene = t.to_string() + long().trim_start_matches("height = \"\"\n");
    let g = Place::new("kopf", &[("scenes/s.toml", &scene), ("characters/m.toml", man)]);
    let load = || skald_core::scene::SceneDesc::load(&g.assets(), "s").unwrap();
    let head = || format!("{:?} {:?} {:?} {:?}", load().sky, load().weather, load().remember, load().env);
    let before = head();
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    p.split("s", 70).unwrap();
    // Alle Werte von [sky] sind Vorgaben, die leere Tabelle muss trotzdem bleiben
    p.format("scenes/s.toml").unwrap();
    p.save().unwrap();
    assert_eq!(head(), before);
    let text = g.read("scenes/s.toml");
    assert!(text.contains("[sky]\n") && text.contains("# Lagen\n[weather]") && !text.contains("pace"), "{text}");
    let table = |p: &Project, w: &str| p.address("s", w).unwrap()[0];
    let (top, sky, weather) = (table(&p, "top"), table(&p, "sky"), table(&p, "weather"));
    p.set(top, "remember", json!(true)).unwrap();
    p.set(sky, "time", json!(6.5)).unwrap();
    p.set(weather, "states.storm.wind", json!(12)).unwrap();
    p.set(weather, "sounds.rain", json!("regen")).unwrap();
    p.open("characters/m.toml").unwrap();
    let m = p.root("characters/m.toml").unwrap();
    p.set(m, "face", json!("jung")).unwrap();
    p.save().unwrap();
    let s = load();
    let w = s.weather.unwrap();
    assert_eq!((s.remember, s.sky.unwrap().time, w.states["storm"].change["wind"]), (Some(true), 6.5, 12.0));
    assert_eq!(w.sounds.rain, "regen");
    assert_eq!(g.read("characters/m.toml"), man.replace("alt", "jung"));
}
#[test]
fn things_are_found_by_words() {
    let g = Place::new("worte", &[("scenes/s.toml", &long()), ("scenes/s/r.toml", ROWS)]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    let n = |w: &str| p.address("s", w).map(|v| v.len());
    assert_eq!((n("held").unwrap(), n("tag:fels").unwrap(), n("kind:light,held").unwrap()), (1, 40, 41));
    assert_eq!((n("group:hof").unwrap(), n("model:fass").unwrap(), n("env").unwrap()), (1, 1, 1));
    let row = p.address("s", "r.toml:7").unwrap()[0];
    assert_eq!(p.get(row, "pos"), Some(json!([4, 5, 6])));
    assert_eq!(p.line(row), Some(7));
    for (w, e) in [("nix", "nothing called"), ("r.toml:99", "only"), ("tag:nix", "matches"), ("ding:x", "use tag:")] {
        let m = n(w).unwrap_err().to_string();
        assert!(m.contains(e), "{m}");
    }
}
const ROWS: &str = "[[place]]
group = \"hof/ost\"
model = \"fass\"
rows = \"\"\"
1 2 3
# leer
4 5 6
\"\"\"
";
#[test]
fn pictures_become_rows_of_their_plane() {
    let one = |i: i32| format!("[[entity]]\nsprite = \"busch\"\npos = [{i}, 2]\nrot = {}\n", i * 15);
    let g = Place::new("bilder", &[("scenes/s.toml", &(0..3).map(one).collect::<String>())]);
    let mut p = Project::new(g.game());
    p.open_scene("s").unwrap();
    let ids: Vec<_> = p.things("scenes/s.toml").into_iter().skip(1).collect();
    p.gather(&ids).unwrap();
    let t = p.text("scenes/s.toml").unwrap();
    assert!(t.contains("rows = \"\"\"\n0 2\n1 2 15\n2 2 30\n") && !t.contains("columns"), "{t}");
}
