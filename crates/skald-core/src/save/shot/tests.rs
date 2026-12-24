//! Steht in der Sicherung nebenher dasselbe wie im gewöhnlichen Spielstand?
use super::Album;
use crate::{assets::Assets, files::Workspace, input::Input, script::Game};
use serde_json::{Map, Value};

const FILES: [(&str, &str); 7] = [
    ("games/t/game.toml", "title = \"t\"\nstart = \"s\"\n[save]\nremember = \"all\"\n"),
    ("games/t/materials.toml", ""),
    ("games/t/scenes/s.toml", "[[entity]]\nname = \"vase\"\nlight = {}\n[[entity]]\nname = \"box\"\npos = [4, 0, 0]\n"),
    ("games/t/scripts/s.luau", ""),
    ("games/t/scenes/t.toml", "[[entity]]\nname = \"rock\"\n"),
    ("games/t/scripts/t.luau", ""),
    ("cache/cooked/font.json", r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#),
];

#[test]
fn what_is_written_while_the_game_runs_equals_a_save() {
    let root = std::env::temp_dir().join(format!("skald_shot_{}", std::process::id()));
    std::fs::remove_dir_all(&root).ok();
    for (f, t) in FILES {
        let p = root.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    let a = Assets::open(&Workspace::flat(root.clone()), "t").unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut album = Album::default();
    let steps = [
        "store.gold = 1",
        "world:find('box').pos = v3(6, 0, 0); world:spawn{ name = 'lamp', pos = v3(1, 2, 3), light = { power = 8 }, save = true }",
        // Verlassen: Die erste Szene hat danach nur noch der andere Thread
        "world:load('t')",
        "store.gold = nil; world:find('rock').pos = v3(0, 1, 0)",
        "world:load('s')",
        "world:find('vase'):remove(); world:find('lamp'):remove()",
        "world:load('t')",
        "require('skald/save').fresh('s')",
    ];
    for code in steps {
        g.eval(code).unwrap();
        for _ in 0..3 {
            let input = Input { dt: 1.0 / 60.0, ..Default::default() };
            g.tick(&a, input, [1920, 1080]).unwrap();
        }
        let shot = g.world.borrow_mut().shot();
        let text = album.write(shot).unwrap();
        // Beide durch denselben Text, damit gerundete Zahlen gleich gerundet sind
        let save = serde_json::to_string(&g.world.borrow_mut().kept(true)).unwrap();
        let read = |t: &str| {
            let mut all: Map<String, Value> = serde_json::from_str(t).unwrap();
            // Ein leerer Teil sagt dasselbe wie keiner
            all.retain(|k, v| !super::PLACES.contains(&&k[..]) || v.as_object().is_some_and(|m| !m.is_empty()));
            all
        };
        assert_eq!(read(text.get()), read(&save), "after {code}");
    }
    std::fs::remove_dir_all(&root).ok();
}
