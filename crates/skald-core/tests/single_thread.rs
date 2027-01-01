mod support;

use skald_core::script::Game;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use support::{game, run};

const PLACES: &str = "work files packages 2d blocks body drive nav land sim net asset sound scene wheel ui core";
const BANNED: [&str; 8] = [
    "thread::spawn",
    "thread::Builder",
    "thread::scope",
    "thread::sleep",
    "thread::park",
    "thread::{",
    "rayon::spawn",
    "rayon::scope",
];
const ALLOWED: [(&str, &str); 14] = [
    ("work/src/", "the one place that knows both kinds of computers"),
    ("sound/src/device/", "a real device"),
    ("sound/src/talk/mic.rs", "a real microphone"),
    ("sound/src/board.rs", "only with a real device, otherwise the call that renders fills the streams"),
    ("net/src/door/host/", "only a host"),
    ("net/src/door/folk.rs", "only a host"),
    ("wheel/src/hub", "only with a real device, the wheel of a bot is told the time"),
    ("asset/src/room.rs", "only prepares files, a finished game has them"),
    ("files/src/replace.rs", "waits only for another program that holds the file"),
    ("core/src/apace.rs", "asks for a single thread first"),
    ("core/src/ai/tend.rs", "asks for a single thread first"),
    ("core/src/script/watch.rs", "asks for a single thread first"),
    ("core/src/land/keep.rs", "the age of a file on the disk"),
    ("core/src/assets/cooker/outlook.rs", "the age of a file on the disk"),
];

fn sources(folder: &Path, all: &mut Vec<PathBuf>) {
    for p in fs::read_dir(folder).unwrap().map(|e| e.unwrap().path()) {
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() && name != "tests" {
            sources(&p, all);
        } else if name.ends_with(".rs") && name != "tests.rs" {
            all.push(p);
        }
    }
}
fn without_tests(text: &str) -> &str {
    let tests = text.match_indices("#[cfg(test)]\nmod ").find(|(at, _)| {
        let line = text[*at..].lines().nth(1).unwrap_or_default();
        line.ends_with('{')
    });
    tests.map_or(text, |(at, _)| &text[..at])
}
fn takes_from_std(text: &str, name: &str) -> bool {
    text.match_indices("time::").any(|(at, word)| {
        let rest = &text[at + word.len()..];
        let list = rest.strip_prefix('{').and_then(|r| r.split('}').next());
        !text[..at].ends_with('_') && list.map_or(rest.starts_with(name), |l| l.contains(name))
    })
}
fn wrong(text: &str) -> Vec<String> {
    let clock = |name: &&str| text.contains(&format!("{name}::now")) && takes_from_std(text, name);
    let clocks = ["Instant", "SystemTime"].into_iter().filter(clock).map(|n| format!("std::time::{n}"));
    clocks.chain(BANNED.into_iter().filter(|b| text.contains(b)).map(String::from)).collect()
}

#[test]
fn a_running_game_asks_only_one_place_for_threads_and_clocks() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let (mut bad, mut used) = (vec![], vec![]);
    for place in PLACES.split(' ') {
        let mut files = vec![];
        sources(&crates.join(format!("skald-{place}/src")), &mut files);
        assert!(!files.is_empty(), "{place}");
        for f in files {
            let text = fs::read_to_string(&f).unwrap().replace("\r\n", "\n");
            let found = wrong(without_tests(&text));
            if found.is_empty() {
                continue;
            }
            let name = f.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/");
            let name = name.trim_start_matches("skald-");
            match ALLOWED.iter().find(|a| name.starts_with(a.0)) {
                Some(a) => used.push(a.0),
                None => bad.push(format!("{name}: {}", found.join(", "))),
            }
        }
    }
    let hint = "in a browser this stops the game, take Instant, SystemTime, aside and Desk of skald_work";
    assert!(bad.is_empty(), "{hint}:\n{}", bad.join("\n"));
    let idle: Vec<_> = ALLOWED.iter().filter(|a| !used.contains(&a.0)).collect();
    assert!(idle.is_empty(), "these exceptions are no longer needed: {idle:?}");
}

#[test]
fn a_clock_of_std_is_found_however_it_is_written() {
    assert_eq!(wrong("let t = std::time::Instant::now();"), ["std::time::Instant"]);
    assert_eq!(
        wrong("use std::{\n    time::{Duration, SystemTime},\n};\nSystemTime::now()"),
        ["std::time::SystemTime"]
    );
    assert_eq!(wrong("use std::{sync::Arc, time::Instant};\nInstant::now()"), ["std::time::Instant"]);
    assert!(wrong("use web_time::Instant;\nuse std::time::Duration;\nInstant::now()").is_empty());
    assert!(wrong("use skald_work::Instant;\nInstant::now()").is_empty());
    assert!(wrong("use std::time::SystemTime;\nfn age() -> SystemTime {}").is_empty());
    assert_eq!(wrong(without_tests("a\n#[cfg(test)]\nmod tests;\nthread::spawn(b)")), ["thread::spawn"]);
    assert!(wrong(without_tests("a\n#[cfg(test)]\nmod tests {\nthread::spawn(b)")).is_empty());
}

#[test]
fn a_prepared_scene_with_a_zone_stands_when_it_is_entered() {
    let zone = "[camera]\npos = [0, 2, 0]\n[[zone]]\nscene = \"yard\"\npos = [0, 0, -40]\nsize = [20, 20]\nnear = 60\n";
    let a = game(
        "prepared_zone",
        &[
            ("scenes/s.toml", ""),
            ("scripts/s.luau", "function start() world:prepare('t') end"),
            ("scenes/t.toml", zone),
            ("scripts/t.luau", "seen = 0 on('zone', function(e) seen += 1 end)"),
            ("scenes/yard.toml", "[[entity]]\nname = \"well\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n"),
        ],
    );
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    for _ in 0..1000 {
        run(&mut g, &a, 1);
        if g.upcoming_zones().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(g.preparing(), Some("t"));
    assert!(g.upcoming_zones().is_some(), "nobody made the scene that was prepared");
    g.eval("world:load('t')").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.world.borrow().scene_name, "t");
    assert_eq!(g.eval("return seen, world:find('well').pos.z").unwrap(), "1 -40");
}
