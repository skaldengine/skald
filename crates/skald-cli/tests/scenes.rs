#![cfg(feature = "dev")]
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game, tally};
use skald_work::{Clock, Part};
use std::{collections::BTreeMap, time::Instant};

fn open(kind: &str, place: &str) -> Assets {
    let root = std::env::temp_dir().join(format!("skald_scenes_{place}"));
    let game = root.join("games").join(kind);
    if !game.exists() {
        skald_start::create(&game, kind, skald_start::kind(kind).unwrap()).unwrap();
        let font = root.join("cache/cooked/font.json");
        std::fs::create_dir_all(font.parent().unwrap()).unwrap();
        std::fs::write(font, r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
    }
    let mut a = Assets::open(&Workspace::flat(root), kind).unwrap();
    let models = a.all_models().unwrap();
    a.load_infos(&models).unwrap();
    a
}
fn step(g: &mut Game, a: &Assets) {
    g.tick(a, Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080]).unwrap();
}
fn change(g: &mut Game, a: &Assets, scene: &str) -> (f32, Vec<Part>) {
    g.eval(&format!("world:load('{scene}')")).unwrap();
    skald_work::begin(Clock::default());
    step(g, a);
    let parts = skald_work::end();
    (parts[0].ms, parts)
}

#[test]
fn a_change_of_scene_compiles_nothing_twice() {
    let a = open("rpg2d", "twice");
    let mut g = Game::new(&a, "start", Default::default()).unwrap();
    step(&mut g, &a);
    change(&mut g, &a, "vault");
    step(&mut g, &a);
    let ((), all) = tally::during(|| {
        change(&mut g, &a, "start");
        change(&mut g, &a, "vault");
    });
    assert_eq!(all.get("script compiled"), None, "{all:?}");
    assert_eq!(g.world.borrow().scene_name, "vault");
}

#[test]
#[ignore = "measures, run it alone"]
fn how_long_a_change_of_scene_takes() {
    let how = std::env::var("SKALD_JIT").unwrap_or("hot".into());
    let mut sum = [0.0; 4];
    for k in skald_start::KINDS.iter() {
        let a = open(k.name, "time");
        let first = Instant::now();
        let mut g = Game::new(&a, &a.info.start, Default::default()).unwrap();
        let first = first.elapsed().as_secs_f32() * 1e3;
        (0..5).for_each(|_| step(&mut g, &a));
        let mut best = (f32::MAX, vec![], 0.0);
        for _ in 0..5 {
            let new = change(&mut g, &a, &a.info.start.clone());
            let at = Instant::now();
            step(&mut g, &a);
            let next = at.elapsed().as_secs_f32() * 1e3;
            (0..5).for_each(|_| step(&mut g, &a));
            if new.0 < best.0 {
                best = (new.0, new.1, next);
            }
        }
        let mut each: Vec<f32> = vec![];
        for _ in 0..600 {
            let at = Instant::now();
            step(&mut g, &a);
            each.push(at.elapsed().as_secs_f32() * 1e3);
        }
        let mean = each.iter().sum::<f32>() / each.len() as f32;
        each.sort_by(f32::total_cmp);
        let worst = each[each.len() - 2];
        for (s, v) in sum.iter_mut().zip([first, best.0, mean, worst]) {
            *s += v;
        }
        println!(
            "MEASURED {how} {} first {first:.1} change {:.1} next {:.1} step {mean:.2} worst {worst:.1}",
            k.name, best.0, best.2
        );
        let mut own = BTreeMap::new();
        best.1.iter().for_each(|p| *own.entry(p.name).or_insert(0.0) += p.own_ms);
        let mut own: Vec<_> = own.into_iter().filter(|p| p.1 > 0.3).collect();
        own.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("PARTS {how} {} {own:.1?}", k.name);
    }
    println!("MEASURED {how} all first {:.0} change {:.0} step {:.2} worst {:.0}", sum[0], sum[1], sum[2], sum[3]);
}
