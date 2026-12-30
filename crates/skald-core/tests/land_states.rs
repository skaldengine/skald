#[allow(dead_code)]
mod support;

use skald_core::{
    assets::Assets,
    files::Workspace,
    land::{Country, Part},
};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use support::{game, place};

const LAND: &str = "size = 512\ngrid = 4\nbase = 20\nhorizon = 0\n[[layer]]\nkind = \"hills\"\nheight = 24\nsize = 180\n\
                    [[spline]]\nname = \"lane\"\nkind = \"road\"\nwidth = 8\nsurface = \"asphalt\"\n\
                    rows = \"\"\"\n-120 -60\n0 -80\n90 40\n\"\"\"\n";

fn cooked() -> PathBuf {
    place("land_states").join("cache/cooked")
}
fn lists() -> usize {
    let all = std::fs::read_dir(cooked().join("land_states")).unwrap().flatten();
    all.filter(|f| f.path().extension().is_some_and(|x| x == "parts")).count()
}
fn there(parts: &[Part]) -> bool {
    parts.iter().all(|p| cooked().join(format!("{}.skm", p.model)).is_file())
}
fn is_whole(c: &Country) -> bool {
    there(&c.parts)
}
fn lane(a: &Assets, z: i32) -> Arc<Country> {
    let file = place("land_states").join("games/t/lands/l.toml");
    std::fs::write(file, LAND.replace("0 -80", &format!("0 {z}"))).unwrap();
    a.land("l").unwrap()
}
fn soon(what: &str, is: impl Fn() -> bool) {
    let begin = Instant::now();
    while !is() {
        assert!(begin.elapsed() < Duration::from_secs(30), "{what}: {} lists", lists());
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn all_errands() {
    while skald_work::spare(Duration::from_secs(1)) {}
}

#[test]
fn a_second_program_keeps_its_pieces_while_the_first_changes_the_land() {
    let a = game("land_states", &[("scenes/s.toml", "land = \"l\"\n"), ("lands/l.toml", LAND)]);
    let b = Assets::open(&Workspace::flat(place("land_states")), "t").unwrap();
    let first = lane(&a, -80);
    assert!(!first.parts.is_empty() && is_whole(&first));

    let mut last = lane(&b, -70);
    let second = last.parts.clone();
    let mut older = vec![first.parts.clone(), second.clone()];
    for z in [-60, -50, -40, -30] {
        last = lane(&b, z);
        older.push(last.parts.clone());
    }
    if skald_work::alone() {
        all_errands();
        assert!(lists() == 6 && older.iter().all(|p| there(p)), "{} lists", lists());
        drop((a, first));
        last = lane(&b, -20);
        all_errands();
        assert!(lists() == 7 && is_whole(&last) && older.iter().all(|p| there(p)), "{} lists", lists());
        return;
    }
    soon("the second state goes", || lists() == 3 && !there(&second));
    assert!(is_whole(&first) && is_whole(&last));

    drop((a, first));
    last = lane(&b, -20);
    soon("the first state goes, too", || lists() == 2);
    assert!(is_whole(&last));
    let again = lane(&b, -30);
    assert!(is_whole(&again));
}
