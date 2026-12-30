use super::{
    beside::{alone, closed},
    *,
};
use std::fs::write;

const LAMP: &str = "[lamp]\na = { set = \"\" }\n";
const GLOW: &str = "#pragma rays plain\nvoid surface(inout Surface s, Point p, Values v) { s.glow = 1; }\n";

fn ready(e: &mut Engine) {
    let begin = Instant::now();
    while let Some(a) = e.r.awaited() {
        assert!(begin.elapsed() < PATIENCE, "still waiting for {:?}", a.programs);
        frame(e);
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn knows(e: &Engine) -> bool {
    e.r.res.own.shelf.find("glow").is_some()
}
fn install(e: &mut Engine) -> Result<(), String> {
    let m = e.a.materials().unwrap();
    e.renew_shaders().and_then(|()| e.use_materials(&m)).map_err(|e| format!("{e:#}"))
}

#[test]
fn the_picture_goes_on_while_a_new_shader_is_made() {
    let p = Place::new("before");
    if !crate::boot::slangc(&p.root()).is_file() {
        assert!(std::env::var_os("CI").is_none(), "the shader compiler is missing");
        return println!("skipped: the shader compiler is missing, scripts/setup brings it");
    }
    let _one = alone();
    let game = p.0.join("games/t");
    write(game.join("materials.toml"), LAMP).unwrap();
    let mut e = p.engine(Some("room"));
    frame(&mut e);
    e.look_ahead(false).unwrap();
    assert_eq!(e.r.awaited(), None, "no shader has changed");

    let gate = closed();
    std::fs::create_dir_all(game.join("shaders")).unwrap();
    write(game.join("shaders/glow.slang"), GLOW).unwrap();
    e.look_ahead(true).unwrap();
    write(game.join("materials.toml"), format!("{LAMP}shader = \"glow\"\n")).unwrap();
    e.look_ahead(false).unwrap();
    (0..3).for_each(|_| frame(&mut e));
    assert!(e.r.awaited().is_some() && !knows(&e), "the old state goes on");
    drop(gate);
    ready(&mut e);
    assert!(!knows(&e), "nothing changes before somebody installs it");
    let made: Vec<_> = e.r.pipelines.prepared().collect();
    assert!(made.contains(&"resolve_own") && made.contains(&"own_gather"), "{made:?}");
    assert!(!made.iter().any(|n| n.starts_with("lighting") || *n == "shade_glass"), "rays never see it: {made:?}");

    install(&mut e).unwrap();
    frame(&mut e);
    assert!(knows(&e));
    let left: Vec<_> = e.r.pipelines.prepared().collect();
    assert!(left.is_empty(), "{left:?} was prepared, but not taken");

    write(game.join("shaders/glow.slang"), GLOW.replace("glow = 1", "glow = one")).unwrap();
    e.look_ahead(true).unwrap();
    ready(&mut e);
    let why = install(&mut e).unwrap_err();
    assert!(why.contains("glow.slang") && knows(&e), "{why}");
}
