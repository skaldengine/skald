mod common;

use common::{CASES, script};
use skald_core::{assets::Assets, files::Workspace, input::Input, script::Game};
use std::path::PathBuf;
use toml::Table;

const PICTURE: &[u8] = include_bytes!("../../skald-start/games/metroidvania/sprites/altar.png");
const BRIDGE: &str = include_str!("../../skald-core/lua/ui/screen.luau");
const LOG: &str = "store.log = ''\nfunction called(n) store.log ..= n .. ' ' end\n";

fn game(name: &str, files: &[(&str, &[u8])]) -> Assets {
    let root: PathBuf = std::env::temp_dir().join(format!("skald_screen_{name}_{}", std::process::id()));
    std::fs::remove_dir_all(&root).ok();
    let base: [(&str, &[u8]); 7] = [
        ("game.toml", b"title = \"t\"\nstart = \"s\"\nlanguages = [\"en\", \"de\"]"),
        ("materials.toml", b""),
        ("scenes/s.toml", b""),
        ("scripts/s.luau", LOG.as_bytes()),
        ("scripts/bridge.luau", BRIDGE.as_bytes()),
        ("ui/wood.png", PICTURE),
        ("ui/lid.png", PICTURE),
    ];
    let write = |to: PathBuf, text: &[u8]| {
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    };
    write(root.join("cache/cooked/font.json"), include_bytes!("../../../assets/font.json"));
    base.iter().chain(files).for_each(|(f, t)| write(root.join("games/t").join(f), t));
    Assets::open(&Workspace::flat(root), "t").unwrap()
}
struct Play<'a> {
    a: &'a Assets,
    g: Game,
}
impl<'a> Play<'a> {
    fn new(a: &'a Assets, code: &str) -> Self {
        let mut p = Self { a, g: Game::new(a, "s", Default::default()).unwrap() };
        p.wait(3, None);
        p.g.eval(code).unwrap_or_else(|e| panic!("{e:#}\n{code}"));
        p.wait(60, None);
        p
    }
    fn wait(&mut self, n: usize, key: Option<&str>) {
        let down = key.map(|k| self.a.desk.settings.actions.bit(k).unwrap()).unwrap_or_default();
        for i in 0..n {
            let mut input = Input { dt: 1.0 / 60.0, ..Default::default() };
            input.down |= if i == 0 { down } else { Default::default() };
            self.g.tick(self.a, input, [1920, 1080]).unwrap();
        }
    }
    fn items(&self) -> Vec<u8> {
        let w = self.g.world.borrow();
        assert!(w.ui.items.len() > 5, "only {} parts are drawn", w.ui.items.len());
        bytemuck::cast_slice(&w.ui.items).to_vec()
    }
    fn log(&mut self) -> String {
        self.g.eval("return store.log").unwrap()
    }
}

#[test]
fn the_engine_draws_a_file_like_the_same_in_luau() {
    for c in &CASES {
        let file = format!("screens/{}.toml", c.name);
        let a = game(c.name, &[(&file, c.toml.as_bytes())]);
        let mut both = [false, true].map(|by_hand| Play::new(&a, &c.script(by_hand, "bridge")));
        let equal = |both: &mut [Play; 2], after: &str| {
            assert!(both[0].items() == both[1].items(), "{} is drawn differently after {after}", c.name);
            assert_eq!(both[0].log(), both[1].log(), "{} after {after}", c.name);
        };
        equal(&mut both, "opening");
        if c.name == "hud" {
            continue;
        }
        for k in ["menu_down", "menu_down", "menu_right", "menu_ok"] {
            both.iter_mut().for_each(|p| p.wait(40, Some(k)));
            if both[0].g.eval("return require('skald/ui').busy()").unwrap() == "true" {
                equal(&mut both, k);
            }
        }
    }
}
#[test]
fn texts_come_from_the_file_of_the_language() {
    let german = r#"
"screen.stall.stall.title" = "Der Stand"
"screen.stall.stall.purse.coins" = "Münzen: {coins}"
"screen.stall.stall.purse.bread" = "Brot: {bread}"
"screen.stall.stall.buy" = "Brot für 2 kaufen"
[screen.stall.stall]
leave = "Gehen"
"#;
    let c = common::case("stall");
    let files: [(&str, &[u8]); 2] = [("screens/stall.toml", c.toml.as_bytes()), ("texts/de.toml", german.as_bytes())];
    let mut a = game("german", &files);
    a.desk.settings.set("game.language", "de".into()).unwrap();
    let mut hand = c.luau.replace("\"The stall\"", "\"Der Stand\"").replace("Coins:", "Münzen:");
    hand = hand.replace("Bread:", "Brot:").replace("Buy bread for 2", "Brot für 2 kaufen");
    hand = hand.replace("\"Leave\"", "\"Gehen\"");
    let file = Play::new(&a, &c.script(false, "bridge"));
    let other = Play::new(&a, &script("stall", Some(&hand), &c.values(), "bridge"));
    assert!(file.items() == other.items());
}
#[test]
fn plural_and_large_text_work_as_in_every_text() {
    let text = "[[block]]\nname = \"pack\"\nkind = \"text\"\ntext = \"{n, plural, one {# wolf} other {# wolves}}\"\n";
    let mut a = game("plural", &[("screens/pack.toml", text.as_bytes())]);
    a.desk.settings.set("access.text_size", 150.into()).unwrap();
    let values: Table = "n = 3".parse().unwrap();
    let hand = "return function(U) return function() return U.text(\"3 wolves\") end, {} end";
    let file = Play::new(&a, &script("pack", None, &values, "bridge"));
    let other = Play::new(&a, &script("pack", Some(hand), &values, "bridge"));
    assert!(file.items() == other.items());
}
