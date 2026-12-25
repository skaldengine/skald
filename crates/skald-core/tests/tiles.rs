mod hilfe;

use hilfe::{game, puppe, run};
use skald_core::{scene::SceneDesc, script::Game, tally, world::Follow};

#[test]
fn a_map_shows_the_tiles_of_the_editor() {
    const FILE: &str = "tiles/doll.toml";
    let scene = "[canvas]\n[[map]]\nname = \"ground\"\ntiles = \"doll\"\nrows = \"#\"\n";
    let text = "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n";
    let a = game("ebene_kacheln", &[("scenes/s.toml", scene), ("scripts/s.luau", ""), (FILE, text)]);
    puppe::doll(&a);
    std::fs::copy(a.game.join("sprites/doll.png"), a.game.join("tiles/doll.png")).unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut f = Follow::adopt(&g.world.borrow());
    let mut change = |new: &str| {
        a.unsaved.replace([(FILE.to_string(), new.into())].into());
        let good = {
            let mut w = g.world.borrow_mut();
            let good = w.retile(&mut f, &[FILE.to_string()].into()).is_ok();
            w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
            good
        };
        let name = g.eval("return canvas:map('ground'):get(v2(0.1, 0.1))").unwrap();
        (good, name.trim_matches('"').to_string())
    };
    assert_eq!(change(text), (true, "rock".into()));
    assert_eq!(change(&text.replace("tile.rock", "tile.moss")), (true, "moss".into()));
    // Falscher Text: Die Karte bleibt, wie sie war
    assert_eq!(change("size = \"big\""), (false, "moss".into()));
    assert_eq!(change(text), (true, "rock".into()));
}
#[test]
fn a_changed_tile_makes_only_its_own_map_solid_again() {
    let map = |name: &str, x: i32| {
        format!("[[map]]\nname = \"{name}\"\ntiles = \"doll\"\npos = [{x}, 0]\nrows = \"\"\"\n##\n##\n\"\"\"\n")
    };
    let scene = format!("[canvas]\n{}{}{}", map("left", 0), map("mid", 20), map("right", 40));
    let text = "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n";
    let a = game("ebene_umriss", &[("scenes/s.toml", &scene), ("scripts/s.luau", ""), ("tiles/doll.toml", text)]);
    puppe::doll(&a);
    std::fs::copy(a.game.join("sprites/doll.png"), a.game.join("tiles/doll.png")).unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    let solid = |g: &Game| {
        let w = g.world.borrow();
        let s = &w.flat.as_ref().unwrap().stage;
        format!("{:?} {:?} {:?}", s.solids.still(), s.edges, s.mass)
    };
    let first = solid(&g);
    let mut turn = |tile: &str| {
        g.eval(&format!("canvas:map('mid'):set(canvas:map('mid').low + v3(0.1, 0.1, 0), {tile})")).unwrap();
        let made = tally::count("tile map made solid", || run(&mut g, &a, 2));
        (made, solid(&g))
    };
    let (made, open) = turn("nil");
    assert_eq!(made, 1);
    assert_ne!(open, first);
    assert_eq!(turn("'rock'"), (1, first));
}
#[test]
fn pictures_and_tiles_come_from_packages_too() {
    let info = "title = \"t\"\nstart = \"s\"\n[packages]\nzoo = \"1\"\n";
    let scene = "[canvas]\n[[map]]\nname = \"ground\"\ntiles = \"doll\"\nrows = \"#\"\n[[entity]]\nsprite = \"doll\"\n";
    let files = [
        ("game.toml", info),
        ("scenes/s.toml", scene),
        ("scripts/s.luau", ""),
        ("packages/zoo/package.toml", "name = \"zoo\"\nversion = \"1.0.0\"\n"),
        ("packages/zoo/tiles/doll.toml", "size = 4\n[tile.rock]\nkey = \"#\"\nsolid = true\n"),
        ("packages/zoo/sprites/note.txt", ""),
    ];
    let a = game("ebene_paket", &files);
    puppe::doll(&a);
    let zoo = a.game.join("packages/zoo");
    std::fs::copy(a.game.join("sprites/doll.png"), zoo.join("tiles/doll.png")).unwrap();
    for end in ["png", "toml"] {
        let file = format!("sprites/doll.{end}");
        std::fs::rename(a.game.join(&file), zoo.join(&file)).unwrap();
    }
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let tile = g.eval("return canvas:map('ground'):get(v2(0.1, 0.1))").unwrap();
    assert_eq!(tile.trim_matches('"'), "rock");
    assert!(a.shelf.get("doll").is_ok() && a.shelf.refresh().is_empty());
}
