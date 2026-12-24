//! Dieselbe Szene in zwei Schreibweisen: Steht am Ende dieselbe Welt da? Für Umbauten an den Dateien großer Szenen.
//! SKALD_OLD=<Ordner mit games/…/scenes/… von früher> cargo test --release -p skald-core --test umzug -- --ignored --nocapture
use skald_core::{assets::Assets, scene::SceneDesc, world::World};
use std::{collections::BTreeMap, path::Path, time::Instant};

#[test]
#[ignore]
fn the_world_is_the_same_as_before() {
    let old = std::env::var("SKALD_OLD").expect("SKALD_OLD names the folder with the old scene files");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = skald_core::files::Workspace::shared(&root, &root);
    let (all, mut bad) = (scenes(Path::new(&old)), vec![]);
    for (game, scene) in &all {
        let mut a = Assets::open(&root, game).unwrap();
        a.load_infos(&a.all_models().unwrap()).unwrap();
        let new = build(&a, scene);
        // Alte Hauptdatei darüber, die Dateien im Ordner leer
        let main = format!("scenes/{scene}.toml");
        let text = std::fs::read_to_string(Path::new(&old).join("games").join(game).join(&main)).unwrap();
        let mut over: BTreeMap<_, std::sync::Arc<str>> =
            SceneDesc::files(&a, scene).into_iter().map(|f| (f, "".into())).collect();
        over.insert(main, text.into());
        a.unsaved.replace(over);
        let was = build(&a, scene);
        println!("{scene}: {} things, {} different", new.len(), different(&was, &new));
        if was != new {
            bad.push(scene);
        }
    }
    assert!(bad.is_empty(), "different: {bad:?}");
}
/// Spiel und Name aller Szenen im Ordner mit den früheren Dateien
fn scenes(old: &Path) -> Vec<(String, String)> {
    let mut all = vec![];
    for g in std::fs::read_dir(old.join("games")).unwrap().flatten() {
        for f in std::fs::read_dir(g.path().join("scenes")).unwrap().flatten().map(|f| f.path()) {
            if f.extension().is_some_and(|e| e == "toml") {
                all.push((g.file_name().into_string().unwrap(), f.file_stem().unwrap().to_string_lossy().into()));
            }
        }
    }
    all.sort();
    all
}
/// Alles, was in der Welt steht, als sortierte Zeilen. Bewuchs ist dabei, sein Ort hängt an der Reihenfolge des Bodens.
fn build(a: &Assets, scene: &str) -> Vec<String> {
    let mut best = f32::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        SceneDesc::load(a, scene).unwrap();
        best = best.min(t.elapsed().as_secs_f32() * 1e3);
    }
    let s = SceneDesc::load(a, scene).unwrap();
    let mut rest = vec![
        format!("{:?} {:?} {:?} {:?} {:?}", s.env, s.camera, s.zone.len(), s.sky, s.weather),
        format!("{:?} {:?} {:?} {:?} {:?}", s.fire, s.script, s.height, s.preload, s.remember),
    ];
    // Gewässer überlappen sich hier nirgends, dann ist auch ihre Reihenfolge gleich
    rest.extend(s.water.iter().map(|w| format!("{w:?}")));
    rest.extend(s.light.iter().map(|l| format!("{l:?}")).chain(s.mist.iter().map(|m| format!("{m:?}"))));
    let t = Instant::now();
    let w = World::new(a, scene, s, 7).unwrap();
    println!("  {scene}: read in {best:.2} ms, built in {:.0} ms", t.elapsed().as_secs_f32() * 1e3);
    let mut v: Vec<String> = w
        .entities
        .iter()
        .map(|e| {
            let body = e.body.as_ref().map(|b| (&b.desc, b.mass, b.on));
            format!(
                "{} {} {:?} {:?} {:?} {} {} {:?} {:?} {} {} {} {} {} {} {:?} {:?} {:?} {body:?} {} {:?} {:?} {}",
                e.model,
                e.name,
                e.pos,
                e.rot,
                e.scale,
                e.snow,
                e.glow,
                e.tint,
                e.paint,
                e.variation,
                e.visible,
                e.wind,
                e.rt,
                e.rt_detail,
                e.far,
                e.tags,
                e.light,
                e.fire,
                e.char.is_some(),
                e.climb,
                e.ladder,
                e.rope.is_some()
            )
        })
        .collect();
    v.extend(rest);
    // −0 und 0 sind derselbe Ort
    v.iter_mut().for_each(|l| *l = l.replace("-0.0,", "0.0,").replace("-0.0)", "0.0)"));
    v.sort();
    v
}
fn different(a: &[String], b: &[String]) -> usize {
    let miss = |a: &[String], b: &[String]| {
        let gone: Vec<_> = a.iter().filter(|l| b.binary_search(l).is_err()).collect();
        gone.iter().take(3).for_each(|l| println!("    only in one: {}", &l[..l.len().min(300)]));
        gone.len()
    };
    miss(a, b).max(miss(b, a))
}
