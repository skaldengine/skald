#![cfg(feature = "dev")]
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use skald_work::{Clock, Part};
use std::path::Path;

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().map(|e| e.unwrap().path()) {
        let to = to.join(e.file_name().unwrap());
        match e.is_dir() {
            true => copy(&e, &to),
            false => drop(std::fs::copy(&e, to).unwrap()),
        }
    }
}
fn open(kind: &str) -> Assets {
    let root = std::env::temp_dir().join("skald_peaks");
    let game = root.join("games").join(kind);
    if !game.exists() {
        skald_start::create(&game, kind, skald_start::kind(kind).unwrap()).unwrap();
        let font = root.join("cache/cooked/font.json");
        std::fs::create_dir_all(font.parent().unwrap()).unwrap();
        std::fs::write(font, r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#).unwrap();
        let info: toml::Table = toml::from_str(&std::fs::read_to_string(game.join("game.toml")).unwrap()).unwrap();
        for name in info.get("packages").and_then(|p| p.as_table()).into_iter().flat_map(|t| t.keys()) {
            let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages").join(name);
            copy(&from, &game.join("packages").join(name));
        }
    }
    let mut a = Assets::open(&Workspace::flat(root), kind).unwrap();
    let models = a.all_models().unwrap();
    a.load_infos(&models).unwrap();
    a
}
fn heap(g: &mut Game) -> f64 {
    g.eval("return collectgarbage('count')").unwrap().parse().unwrap()
}

const RUNS: usize = 7;
const STEPS: usize = 600;

#[test]
#[ignore = "measures, run it alone"]
fn where_the_slowest_step_comes_from() {
    let set = |n: &str| std::env::var(n).unwrap_or("-".into());
    let how = format!("jit={} gc={} hands={}", set("SKALD_JIT"), set("SKALD_GC"), set("SKALD_HANDS"));
    let mut sums = [0.0; 4];
    let kinds = skald_start::KINDS.iter().count() as f32;
    for k in skald_start::KINDS.iter() {
        let a = open(k.name);
        let mut best: Vec<(f32, Vec<Part>)> = vec![(f32::MAX, vec![]); STEPS];
        let (mut raw, mut heaps) = (vec![], vec![0.0; STEPS]);
        for run in 0..RUNS {
            let mut g = Game::new(&a, &a.info.start, Default::default()).unwrap();
            if set("SKALD_GC") == "0" {
                g.eval("collectgarbage('stop')").unwrap();
            }
            let mut each = vec![];
            for (at, best) in best.iter_mut().enumerate() {
                skald_work::begin(Clock::default());
                g.tick(&a, Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080]).unwrap();
                let parts = skald_work::end();
                let ms = parts[0].ms;
                each.push((ms, at));
                if ms < best.0 {
                    *best = (ms, parts);
                }
                if run == RUNS - 1 {
                    heaps[at] = heap(&mut g);
                }
            }
            let mut late = each[5..].to_vec();
            late.sort_by(|a, b| b.0.total_cmp(&a.0));
            raw.push(late[1]);
        }
        let tell = |parts: &[Part]| {
            let mut own: Vec<_> = parts.iter().filter(|p| p.own_ms > 0.02).map(|p| (p.own_ms, p.name)).collect();
            own.sort_by(|a, b| b.0.total_cmp(&a.0));
            own.iter().take(5).map(|(ms, n)| format!("{n} {ms:.2}")).collect::<Vec<_>>().join(", ")
        };
        let mut order: Vec<usize> = (5..STEPS).collect();
        order.sort_by(|a, b| best[*b].0.total_cmp(&best[*a].0));
        let middle = best[order[order.len() / 2]].0;
        for at in &order[..4] {
            let fell = heaps[*at] - heaps[at - 1];
            println!(
                "PEAK {how} | {} step {at}: {:.2} heap {fell:+.0} KB | {}",
                k.name,
                best[*at].0,
                tell(&best[*at].1)
            );
        }
        println!("PEAK {how} | {} middle {middle:.2} | {}", k.name, tell(&best[order[order.len() / 2]].1));
        let first = best[..5].iter().map(|b| format!("{:.2}", b.0)).collect::<Vec<_>>().join(" ");
        println!("PEAK {how} | {} first five {first} | second highest of each run {raw:.2?}", k.name);
        raw.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ten = order[..10].iter().map(|at| best[*at].0).sum::<f32>() / 10.0;
        for (s, v) in sums.iter_mut().zip([middle, best[order[1]].0, ten, raw[RUNS / 2].0]) {
            *s += v / kinds;
        }
    }
    let [middle, again, ten, seen] = sums;
    println!(
        "ALL {how} middle {middle:.3} | second highest that comes again {again:.3} | mean of ten {ten:.3} | second highest seen {seen:.3}"
    );
}
