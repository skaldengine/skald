use super::{beside::alone, *};
use std::fs::write;

const MATERIALS: &str =
    "[lamp]\na = { set = \"\" }\nshader = \"glow\"\n[pane]\na = { set = \"\" }\nshader = \"mist\"\n";
const PLAIN: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.glow = 1; }\n";

fn chosen(e: &Engine) -> Option<&'static str> {
    e.r.pipelines.own().chosen.map(|c| c.file)
}
fn game(name: &str) -> Option<Place> {
    let p = Place::new(name);
    if !crate::boot::slangc(&p.root()).is_file() {
        assert!(std::env::var_os("CI").is_none(), "the shader compiler is missing");
        println!("skipped: the shader compiler is missing, scripts/setup brings it");
        return None;
    }
    let game = p.0.join("games/t");
    std::fs::create_dir_all(game.join("shaders")).unwrap();
    write(game.join("materials.toml"), MATERIALS).unwrap();
    for (scene, material) in [("room", "lamp"), ("hall", "pane")] {
        write(game.join(format!("scenes/{scene}.toml")), format!("preload = [\"{material}\"]\n")).unwrap();
        write(game.join(format!("scripts/{scene}.luau")), "").unwrap();
    }
    ["glow", "mist"].iter().for_each(|n| write(game.join(format!("shaders/{n}.slang")), PLAIN).unwrap());
    Some(p)
}

#[test]
fn every_scene_brings_a_program_with_its_own_shaders() {
    let _one = alone();
    let Some(p) = game("worn") else { return };
    let a = Assets::open(&p.root(), "t").unwrap();
    let first = |scene| wanted(&a, scene, false).unwrap().worn.unwrap();
    assert_eq!(first("room").shaders.into_iter().collect::<Vec<_>>(), ["glow"]);
    assert!(!first("room").alone);

    let mut e = p.engine(Some("room"));
    e.gently();
    e.play_for_someone();
    frame(&mut e);
    let room = chosen(&e).unwrap();
    leave(&mut e, "hall");
    arrive(&mut e, frame);
    frame(&mut e);
    let hall = chosen(&e).unwrap();
    assert_ne!(room, hall);
    leave(&mut e, "ring");
    arrive(&mut e, frame);
    assert_eq!(chosen(&e), Some(hall), "nothing there wears a shader, so nothing has to change");
    leave(&mut e, "room");
    arrive(&mut e, frame);
    assert_eq!(chosen(&e), Some(room));
    let late: Vec<_> = e.r.pipelines.late().filter(|n| n.starts_with("resolve_own")).collect();
    assert!(late.is_empty(), "the picture waited for {late:?}");
}
#[test]
fn a_shader_that_changes_reaches_the_program_of_the_scene() {
    let _one = alone();
    let Some(p) = game("worn-change") else { return };
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    let room = chosen(&e).unwrap();
    write(p.0.join("games/t/shaders/glow.slang"), PLAIN.replace("= 1", "= 2")).unwrap();
    e.look_ahead(true).unwrap();
    let begin = Instant::now();
    while e.r.awaited().is_some() {
        assert!(begin.elapsed() < PATIENCE);
        frame(&mut e);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(e.r.pipelines.prepared().any(|n| n == "resolve_own"));
    e.renew_shaders().unwrap();
    frame(&mut e);
    let left: Vec<_> = e.r.pipelines.prepared().collect();
    assert!(left.is_empty(), "{left:?} was prepared, but not taken");
    assert_eq!(chosen(&e), Some(room));
    let text = &e.r.pipelines.own().made[&room.replace("own_resolve", "own_game_things")];
    assert!(text.contains("s.glow = 2"));
}
