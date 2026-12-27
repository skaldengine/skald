use super::{Editor, Project};
use serde_json::{Value, json};
use std::fs::{self, File};

const SENTENCE: &str = "This scene is 3D, but SKALD_WITHOUT turns off";

fn place(name: &str) -> Project {
    let p = Project::new(name);
    let game = "title = \"t\"\nstart = \"menu\"\nheight = \"none\"\nload = \"scene\"\n";
    let land = "size = 64\nbase = 2\n[[ground]]\nname = \"meadow\"\nmaterial = { set = \"\" }\n";
    let files = [
        ("game.toml", game),
        ("materials.toml", ""),
        ("lands/hill.toml", land),
        ("scenes/menu.toml", "[canvas]\nheight = 10\n"),
        ("scenes/room.toml", ""),
        ("scenes/ring.toml", "land = \"hill\"\n[camera]\npos = [0, 9, 9]\ntarget = [0, 2, 0]\n"),
        ("scripts/menu.luau", ""),
        ("scripts/room.luau", ""),
        ("scripts/ring.luau", ""),
    ];
    for (f, t) in files {
        let to = p.0.join(f);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::write(to, t).unwrap();
    }
    p
}
fn dev(p: &Project, without: &str) -> Editor {
    let log = p.0.parent().unwrap().join("dev.txt");
    let to = File::create(&log).unwrap();
    let mut c = p.command(env!("CARGO_BIN_EXE_skald"));
    c.args(["dev", "--headless", "--no-gpu"]).env("SKALD_WITHOUT", without);
    let child = c.stdout(to.try_clone().unwrap()).stderr(to).spawn().unwrap();
    let mut dev = Editor { child, log };
    dev.until("the dev mode takes commands", || p.0.join("cache/dev.json").exists());
    dev
}
fn goes_on(p: &Project, scene: &str) {
    let now = p.works("step --frames 2");
    assert_eq!((&now["scene"], &p.works("state")["error"]), (&json!(scene), &Value::Null), "{now}");
}

#[test]
fn the_dev_mode_goes_from_a_flat_menu_into_a_landscape_and_back() {
    let p = place("flat_start");
    let _dev = dev(&p, "");
    goes_on(&p, "menu");
    for scene in ["ring", "menu"] {
        p.works(&format!("eval world:load('{scene}')"));
        goes_on(&p, scene);
        p.works(&format!("restart --scene {scene}"));
        goes_on(&p, scene);
    }
}
#[test]
fn a_card_without_3d_says_so_and_the_menu_still_works() {
    let p = place("flat_card");
    let _dev = dev(&p, "world");
    for scene in ["room", "ring"] {
        p.works(&format!("eval world:load('{scene}')"));
        let error = p.skald("step --frames 2").unwrap_err();
        assert!(error.contains(SENTENCE), "{scene}: {error}");
        p.works("restart --scene menu");
        goes_on(&p, "menu");
    }
}
