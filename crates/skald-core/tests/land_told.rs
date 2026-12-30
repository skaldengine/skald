#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, files::Workspace, land::Reads, script::Game};
use std::{fs::File, sync::Arc, time::Duration};
use support::{game, place, run};

const LAND: &str = "size = 256\nbase = 5\nhorizon = 0\n[[ground]]\nname = \"soil\"\nmaterial = { set = \"clay\" }\n";
const INK: &str = "float3 screen(Pixel p, Values v) { return p.color; }\n";
const YARD: &str = "[[entity]]\nmodel = \"worm\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n";
const ZONES: usize = 40;

fn sets(a: &Assets) -> String {
    let all = a.materials().unwrap().into_iter().filter(|m| m.0.starts_with("land_"));
    all.map(|(n, m)| format!("{n} {}", m.a.set)).collect::<Vec<_>>().join(", ")
}
fn write(name: &str, file: &str, bytes: impl AsRef<[u8]>) {
    std::fs::write(place(name).join("games/t").join(file), bytes).unwrap();
}
fn since(a: &Assets, before: Reads) -> [u32; 2] {
    let now = a.land_reads();
    [now.texts - before.texts, now.parsed - before.parsed]
}

#[test]
fn what_did_not_change_is_parsed_once() {
    let a = game("told_once", &[("lands/l.toml", LAND), ("scenes/s.toml", "land = \"l\"\n")]);
    let first = a.land("l").unwrap();
    for _ in 0..5 {
        assert_eq!(sets(&a), "land_l_soil clay");
        assert!(Arc::ptr_eq(&a.land("l").unwrap(), &first));
    }
    assert_eq!(a.land_reads().parsed, 1);
    write("told_once", "lands/l.toml", format!("# a note\n{LAND}"));
    assert!(Arc::ptr_eq(&a.land("l").unwrap(), &first), "a note changes nothing in the land");
    assert_eq!(a.land_reads().parsed, 2);
}
#[test]
fn a_saved_file_counts_even_with_the_same_length_and_time() {
    let a = game("told_saved", &[("lands/l.toml", LAND), ("lands/l/more.toml", "")]);
    assert_eq!(sets(&a), "land_l_soil clay");
    let file = place("told_saved").join("games/t/lands/l.toml");
    let then = file.metadata().unwrap().modified().unwrap();
    std::fs::write(&file, LAND.replace("clay", "sand")).unwrap();
    File::options().write(true).open(&file).unwrap().set_modified(then).unwrap();
    assert_eq!(sets(&a), "land_l_soil sand");
    write("told_saved", "lands/l/more.toml", "[[ground]]\nname = \"way\"\nmaterial = { set = \"clay\" }\n");
    assert_eq!(sets(&a), "land_l_soil sand, land_l_way clay");
    std::fs::remove_file(place("told_saved").join("games/t/lands/l/more.toml")).unwrap();
    std::fs::write(&file, LAND).unwrap();
    assert_eq!(sets(&a), "land_l_soil clay");
}
#[test]
fn a_mistake_is_told_every_time_and_forgotten_with_its_repair() {
    let a = game("told_wrong", &[("lands/l.toml", LAND)]);
    assert_eq!(sets(&a), "land_l_soil clay");
    write("told_wrong", "lands/l.toml", LAND.replace("base = 5", "bose = 5"));
    let wrong = || format!("{:#}", a.materials().err().unwrap());
    assert!(wrong().contains("lands/l.toml") && wrong().contains("bose"), "{}", wrong());
    write("told_wrong", "lands/l.toml", LAND);
    assert_eq!(sets(&a), "land_l_soil clay");
}
#[test]
fn a_changed_package_counts() {
    let info = "title = \"t\"\nstart = \"s\"\n[packages]\nlent = \"1.0\"\n";
    let lent = "format = 2\nname = \"lent\"\nversion = \"1.0.0\"\n";
    let files = [("game.toml", info), ("packages/lent/package.toml", lent), ("packages/lent/lands/hill.toml", LAND)];
    let mut a = game("told_package", &files);
    assert_eq!(sets(&a), "land_hill_soil clay");
    write("told_package", "packages/lent/lands/hill.toml", LAND.replace("clay", "sand"));
    assert_eq!(sets(&a), "land_hill_soil sand");
    write("told_package", "game.toml", "title = \"t\"\nstart = \"s\"\n");
    a.reread().unwrap();
    assert_eq!(sets(&a), "");
}
#[test]
fn a_changed_picture_and_a_changed_biome_make_a_new_land() {
    let land = format!("{LAND}[[layer]]\nkind = \"image\"\nfile = \"h.r32\"\nheight = 9\n[[biome]]\nfile = \"wood\"\n");
    let wood = "[[plant]]\nname = \"pine\"\nmodels = [\"pine\"]\nspacing = 9\n";
    let a = game("told_picture", &[("lands/l.toml", &land), ("biomes/wood.toml", wood), ("lands/h.r32", "")]);
    let high = |n: usize, v: f32| (0..n * n).flat_map(|k| (k as f32 * v).to_le_bytes()).collect::<Vec<u8>>();
    write("told_picture", "lands/h.r32", high(4, 0.1));
    let first = a.land("l").unwrap();
    write("told_picture", "lands/h.r32", high(8, 0.1));
    let second = a.land("l").unwrap();
    assert!(!Arc::ptr_eq(&first, &second), "another picture");
    write("told_picture", "biomes/wood.toml", wood.replace('9', "7"));
    let third = a.land("l").unwrap();
    assert!(!Arc::ptr_eq(&second, &third), "another biome");
    assert!(Arc::ptr_eq(&a.land("l").unwrap(), &third));
    assert_eq!(a.land_reads().parsed, 1);
}
#[test]
fn many_zones_read_the_description_once() {
    let zone =
        |k: usize| format!("[[zone]]\nscene = \"yard\"\npos = [{}, 5, 90]\nsize = [2, 2]\nnear = 40\n", 80 + k % 4);
    let scene = format!("land = \"l\"\n[camera]\npos = [-100, 9, -100]\n{}", (0..ZONES).map(zone).collect::<String>());
    let files = [
        ("lands/l.toml", LAND),
        ("shaders/ink.slang", INK),
        ("scenes/s.toml", &scene[..]),
        ("scenes/yard.toml", YARD),
        ("scripts/s.luau", "function tick() if way then cam.pos += way end end"),
    ];
    let a = game("told_zones", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let here = |g: &Game| g.world.borrow().zone_count().here;
    assert_eq!((here(&g), a.land_reads().parsed), (0, 1));

    let before = a.land_reads();
    g.eval("cam.pos = v3(80, 9, 90); cam:cut()").unwrap();
    run(&mut g, &a, 1);
    assert_eq!((here(&g), since(&a, before)), (ZONES, [1, 0]), "a jump");

    g.eval("cam.pos = v3(-20, 9, 90); cam:cut()").unwrap();
    run(&mut g, &a, 1);
    assert_eq!(here(&g), 0);
    let before = a.land_reads();
    g.eval("way = v3(0.2, 0, 0)").unwrap();
    run(&mut g, &a, 500);
    let (came, [texts, parsed]) = (here(&g), since(&a, before));
    assert!(came > 0 && parsed == 0 && texts as usize <= ZONES, "{came} zones came, {texts} texts, {parsed} parsed");
}
#[test]
fn lists_are_held_for_one_reload_and_no_longer() {
    let mut a = game("told_held", &[("lands/l.toml", LAND)]);
    let write = |set: &str| write("told_held", "lands/l.toml", LAND.replace("clay", set));
    let lists = a.hold_lists();
    let inner = a.hold_lists();
    assert_eq!(sets(&a), "land_l_soil clay");
    write("sand");
    drop(inner);
    assert_eq!(sets(&a), "land_l_soil clay", "one reload sees one state");
    a.reread().unwrap();
    assert_eq!(sets(&a), "land_l_soil sand", "other packages, other lists");
    let copy = a.clone();
    drop(lists);
    write("rock");
    assert_eq!((sets(&a), sets(&copy)), ("land_l_soil rock".into(), "land_l_soil rock".into()));
}
#[test]
fn a_reload_ends_like_a_fresh_start_and_does_not_read_the_land_for_every_zone() {
    let zone = |k: usize| format!("[[zone]]\nscene = \"yard\"\npos = [{}, 5, 90]\nsize = [2, 2]\nnear = 40\n", 80 + k);
    let scene = |fov: u32| {
        let zones: String = (0..ZONES).map(|k| zone(k % 4)).collect();
        format!("land = \"l\"\n[camera]\npos = [80, 9, 90]\nfov = {fov}\n{zones}")
    };
    let files = [
        ("game.toml", "title = \"t\"\nstart = \"s\"\nload = \"scene\"\n"),
        ("lands/l.toml", LAND),
        ("shaders/ink.slang", INK),
        ("scenes/s.toml", &scene(50)[..]),
        ("scenes/yard.toml", YARD),
        ("scripts/s.luau", "function tick() cam.pos += v3(0.1, 0, 0) end"),
    ];
    let mut a = game("told_reload", &files);
    let mut old = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut old, &a, 5);
    write("told_reload", "scenes/s.toml", scene(70));

    let before = a.land_reads();
    let lists = a.hold_lists();
    a.reread().unwrap();
    a.models_for("s").unwrap();
    let mats = a.materials().unwrap();
    a.needs_with("s", &[], &mats).unwrap();
    let zones: Vec<String> = old.world.borrow().zones.iter().map(|z| z.desc.scene.clone()).collect();
    zones.iter().for_each(|z| drop(a.needs_with(z, &[], &mats).unwrap()));
    let new = old.resimulate(&a, 5, Duration::MAX).unwrap();
    drop(lists);
    let [texts, parsed] = since(&a, before);
    assert!((texts as usize) < ZONES / 2 && parsed == 0, "{texts} texts, {parsed} parsed");

    let mut b = Assets::open(&Workspace::flat(place("told_reload")), "t").unwrap();
    b.models = a.models.clone();
    let mut fresh = Game::new(&b, "s", Default::default()).unwrap();
    run(&mut fresh, &b, 5);
    let state = |g: &Game| {
        let w = g.world.borrow();
        let all = w.entities.iter().map(|e| format!("{} {:?} {:?} {:?}", e.id, e.pos, e.rot, w.whence(e)));
        (w.zone_count().here, w.cam.fov, format!("{:?}", w.cam.pos), all.collect::<Vec<_>>())
    };
    assert_eq!(state(&new), state(&fresh));
    assert_eq!(state(&new).0, ZONES);
    assert_ne!(state(&new).1, state(&old).1, "the change has arrived");
}
