//! Kein Test, sondern ein Blick auf die Menüs ohne Grafikkarte: schreibt je Seite die Teile der Oberfläche nach
//! `cache/menu/<Seite>.ui`. `python art/labor/einstellungen/menubild.py` malt sie.
//! `cargo test --release -p skald-core --test menubild -- --ignored`
#[allow(dead_code)]
mod hilfe;

use hilfe::{frame, game};
use skald_core::{
    input::Input,
    script::Game,
    settings::{Machine, Pick, Stats},
};
use std::path::Path;

/// So sieht ein gewöhnlicher Rechner aus
fn machine() -> Machine {
    let mut m = Machine { card: "Intel(R) Arc(TM) A750 Graphics".into(), ..Default::default() };
    let mut list = |n: &str, v: &[(&str, &str)]| {
        m.lists.insert(n.into(), std::iter::once(Pick::auto()).chain(v.iter().map(|p| Pick::new(p.0, p.1))).collect());
    };
    list("monitors", &[("a", "1: 2560×1440, 165 Hz"), ("b", "2: 1920×1080, 60 Hz")]);
    let sizes = ["2560 × 1440", "1920 × 1080", "1600 × 900", "1280 × 720"];
    list("resolutions", &sizes.map(|s| (s, s)));
    list("upscale_modes", &[("quality", "Quality, 67 %"), ("performance", "Performance, 50 %")]);
    list("audio", &[("k", "Kopfhörer (USB Audio)"), ("l", "Lautsprecher (Realtek High Definition Audio)")]);
    let mut dlss = Pick::new("dlss", "NVIDIA DLSS");
    dlss.missing = Some("Needs a GeForce RTX".into());
    m.lists.insert("upscalers".into(), vec![Pick::new("skald", "Skald"), Pick::new("fsr", "AMD FSR 3.1"), dlss]);
    m.lists.insert("frames".into(), vec![Pick::both("0", "Off", "Aus")]);
    m
}

const TITLE: &str = "menu.title({ title = 'Armillary', sub = 'A room for every setting', items = { { 'Enter the court', \
                     print }, { 'Settings', 'settings' }, { 'Quit', 'quit' } }, note = 'Skald lab' })";
const ASK: &str = "menu.ask({ title = 'Overwrite this save?', text = 'The game of yesterday, 21:40, will be gone.', \
                   choices = { { 'Overwrite', print }, { 'Keep it' } }, time = 12 })";

#[test]
#[ignore]
fn menus() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let font = std::fs::read_to_string(root.join("assets/font.json")).unwrap();
    let script = "menu = require('skald/menu') menu.style({ version = true, accent = { 0.96, 0.66, 0.30 } })";
    let options = "languages = ['en', 'de']\nuse = ['access.aim_assist', 'access.flashes', 'sound.voice']";
    let files = [
        ("game.toml", "title = 't'\nstart = 's'\nversion = '1.4.2'"),
        ("scenes/s.toml", ""),
        ("scripts/s.luau", script),
        ("settings.toml", options),
        ("../../cache/cooked/font.json", &font),
    ];
    let mut a = game("menubild", &files);
    a.desk.machine = machine().into();
    a.desk.stats = Stats { gpu_ms: 9.7, fps: 71.0, memory: [4310.0, 8096.0], ..a.desk.stats };
    let out = root.join("cache/menu");
    std::fs::create_dir_all(&out).unwrap();
    for lang in ["en", "de"] {
        a.desk.settings.set("game.language", lang.into()).unwrap();
        let tabs = ["graphics", "picture", "display", "controls", "keys", "sound", "access"];
        let mut pages: Vec<(String, String, &[&str])> =
            tabs.iter().map(|t| (t.to_string(), format!("menu.settings({{ tab = '{t}' }})"), &[][..])).collect();
        pages.push(("graphics_unten".into(), "menu.settings({ tab = 'graphics' })".into(), &["menu_up"; 1]));
        pages.push(("graphics_liste".into(), "menu.settings({ tab = 'graphics' })".into(), &["menu_down", "menu_ok"]));
        pages.push(("keys_warten".into(), "menu.settings({ tab = 'keys' })".into(), &["menu_down", "menu_ok"]));
        pages.push(("pause".into(), "menu.pause({ note = 'The court waits.' })".into(), &[]));
        pages.push(("titel".into(), TITLE.into(), &["menu_down"]));
        pages.push(("frage".into(), ASK.into(), &[]));
        for (name, code, keys) in pages {
            let mut g = Game::new(&a, "s", Default::default()).unwrap();
            let step = |g: &mut Game, i: Input| g.tick(&a, i, [1920, 1080]).unwrap();
            step(&mut g, frame());
            g.eval(&code).unwrap();
            (0..60).for_each(|_| step(&mut g, frame()));
            for k in keys {
                let mut i = frame();
                i.down |= a.desk.settings.actions.bit(k).unwrap();
                step(&mut g, i);
                (0..30).for_each(|_| step(&mut g, frame()));
            }
            let w = g.world.borrow();
            std::fs::write(out.join(format!("{name}_{lang}.ui")), bytemuck::cast_slice(&w.ui.items)).unwrap();
        }
    }
}
