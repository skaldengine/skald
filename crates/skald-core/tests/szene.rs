//! Szenen aus mehreren Dateien, Zeilen in `[[place]]` und Prefabs in der laufenden Welt.
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

const CAMP: &str = "
[[entity]]
name = \"zelt\"
pos = [0, 1, 0]
collider = { shape = \"box\", size = [1, 1, 1] }
[[entity]]
name = \"ball\"
pos = [2, 3, 0]
mass = 2
collider = { shape = \"sphere\", size = [0.5] }
[[light]]
pos = [0, 2, 0]
";

#[test]
fn one_prefab_per_line() {
    let rows = "[[prefab]]\nprefab = \"lager\"\nname = \"l\"\nrows = \"\"\"\n10 0 0\n20 0 0 90 0 0 2\n\"\"\"\n";
    let a = game("zeilen", &[("scenes/s.toml", rows), ("prefabs/lager.toml", CAMP), ("scripts/s.luau", "")]);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    let w = g.world.borrow();
    let ball = w.entities.iter().find(|e| e.name == "l2/ball").expect("the second one");
    assert!((ball.pos - glam::Vec3::new(20.0, 6.0, -4.0)).length() < 1e-3, "{}", ball.pos);
    assert_eq!(w.entities.iter().filter(|e| e.name == "l1/zelt").count(), 1);
}
#[test]
fn a_scene_of_many_files() {
    let a = game(
        "teile",
        &[
            ("scenes/s.toml", "preload = [\"lager\"]\n[[entity]]\nname = \"a\"\nmodel = \"wurm\"\n"),
            ("scenes/s/b.toml", "[[entity]]\nname = \"c\"\nmodel = \"wurm\"\n"),
            ("scenes/s/b/x.toml", "[[entity]]\nname = \"d\"\nmodel = \"wurm\"\n"),
            (
                "scenes/s/a.toml",
                "[[place]]\nmodel = \"wurm\"\ntags = [\"viele\"]\nglow = 2\nrows = \"\"\"\n1 2 3\n4 5 6 90 0 0 2 0.25\n\"\"\"\n",
            ),
            ("prefabs/lager.toml", CAMP),
            ("scripts/s.luau", ""),
        ],
    );
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    {
        let w = g.world.borrow();
        let all: Vec<_> = w.entities.iter().map(|e| w.whence(e).unwrap()).collect();
        // Hauptdatei, dann der Ordner nach Pfad: "b.toml" vor "b/x.toml", weil "." vor "/" kommt
        let want =
            ["scenes/s.toml:2", "scenes/s/b.toml:1", "scenes/s/b/x.toml:1", "scenes/s/a.toml:6", "scenes/s/a.toml:7"];
        assert_eq!(all, want);
        let e = &w.entities[4];
        assert_eq!(
            (e.pos.to_array(), e.scale.x, e.variation, e.glow, e.row),
            ([4.0, 5.0, 6.0], 2.0, 0.25, 2.0, Some(1))
        );
    }
    assert_eq!(g.eval("return #world:all('viele')").unwrap(), "2");
    // Ein Prefab aus dem Skript: ein Ding, das alles Feste mit sich trägt
    g.eval("lager = world:spawn{ prefab = 'lager', name = 'l', pos = v3(10, 0, 0) }").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(
        g.eval("return world:find('l/zelt').pos.x, world:ray(v3(10, 9, 0), v3(0, -1, 0), 20).pos.y").unwrap(),
        "10 2"
    );
    g.eval("lager.pos = v3(20, 1, 0)").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(
        g.eval("return world:find('l/zelt').pos.x, world:ray(v3(20, 9, 0), v3(0, -1, 0), 20).pos.y").unwrap(),
        "20 3"
    );
    // Der Ball ist frei und fällt
    assert!(g.eval("return world:find('l/ball').pos.x").unwrap().starts_with("12"));
    g.eval("lager:remove()").unwrap();
    assert_eq!(g.eval("return tostring(world:find('l/zelt'))").unwrap(), "nil");
    let e = g.eval("world:spawn{ prefab = 'haus' }").unwrap_err().to_string();
    assert!(e.contains("not loaded") && e.contains("lager"), "{e}");
}

/// Kein Test, sondern eine Messung: cargo test --release -p skald-core --test szene -- --ignored --nocapture
#[test]
#[ignore]
fn how_long_a_hundred_thousand_rows_take() {
    let rows: String = (0..100_000)
        .map(|i| {
            format!(
                "{:.3} {:.3} {:.3} {:.1} 0 0 {:.3}\n",
                i as f32 * 0.37,
                i as f32 * 0.01,
                i as f32 * 0.21,
                i % 360,
                1.0 + (i % 7) as f32 * 0.1
            )
        })
        .collect();
    let text = format!("[[place]]\nmodel = \"wurm\"\nrows = \"\"\"\n{rows}\"\"\"\n");
    let a = game("viele_zeilen", &[("scenes/s.toml", &text), ("scripts/s.luau", "")]);
    let t = std::time::Instant::now();
    let s = skald_core::scene::SceneDesc::load(&a, "s").unwrap();
    println!("read {} rows in {:.1} ms", s.place[0].rows.len(), t.elapsed().as_secs_f32() * 1e3);
    let t = std::time::Instant::now();
    let w = skald_core::world::World::new(&a, "s", s, 7).unwrap();
    println!("built {} things in {:.1} ms", w.entities.len(), t.elapsed().as_secs_f32() * 1e3);
}
