mod support;

use skald_core::{assets::Assets, script::Game};
use support::game;

const WHY: &str = "does not name a file of the game";
const SCRIPT: &str = r#"
    function read(what, name)
        local ok, found = pcall(what, name)
        return ok and "read" or tostring(found)
    end
"#;

fn open(name: &str) -> Assets {
    let files = [
        ("scenes/s.toml", ""),
        ("scripts/s.luau", SCRIPT),
        ("scripts/more.luau", "return { a = 1 }"),
        ("weapons/axe.toml", "damage = 3"),
        ("../../notes.toml", "secret = 1"),
        ("../../notes.luau", "return 'secret'"),
        ("../../notes.skraw", ""),
        ("../../notes.png", ""),
    ];
    game(name, &files)
}

#[test]
fn a_script_reads_only_files_of_its_game() {
    let a = open("names_script");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut read = |what: &str, name: &str| g.eval(&format!("return read({what}, [[{name}]])")).unwrap();
    for (what, name) in [("require", "more"), ("data", "weapons/axe"), ("folder", "weapons"), ("folder", "nowhere")] {
        assert_eq!(read(what, name), "read", "{what} {name}");
    }
    let whole = a.game.join("../../notes").to_string_lossy().into_owned();
    for (what, name) in [
        ("data", "../../notes"),
        ("data", "weapons/../../../notes"),
        ("data", r"..\..\notes"),
        ("data", whole.as_str()),
        ("require", "../../../notes"),
        ("folder", "../.."),
        ("folder", "/"),
        ("folder", "C:"),
    ] {
        let said = read(what, name);
        assert!(said.contains(WHY) && said.contains(&format!("{what}(")), "{what} {name}: {said}");
    }
    let said = read("data", "weapons/sword");
    assert!(said.contains("is missing") && !said.contains(WHY), "{said}");
}
#[test]
fn what_a_scene_names_lies_in_the_game() {
    let a = open("names_scene");
    let e = format!("{:#}", a.mesh("../../../notes").err().unwrap());
    assert!(e.contains(WHY), "{e}");
    let e = format!("{:#}", a.set("../../../notes").err().unwrap());
    assert!(e.contains(WHY), "{e}");
    let e = format!("{:#}", a.height_map("../../notes.png").err().unwrap());
    assert!(e.contains(WHY), "{e}");
    let e = format!("{:#}", a.text("scenes/../../../notes.toml").unwrap_err());
    assert!(e.contains(WHY), "{e}");
    assert!(!a.has("../../notes.toml") && !a.cook.has_mesh("../../../notes"));
    assert!(a.has("weapons/axe.toml"));
}
#[test]
fn what_is_computed_stays_in_the_folder_for_it() {
    let a = open("names_cache");
    for name in ["../../out", "/out", "C:/out", r"..\out"] {
        assert!(a.cook.mesh_files(name).1.starts_with(&a.cook.cooked), "{name}");
        assert!(a.cook.set_files(name).1.iter().all(|p| p.starts_with(&a.cook.cooked)), "{name}");
    }
}
#[test]
fn text_that_is_not_saved_yet_is_no_way_around() {
    let a = open("names_unsaved");
    let new = [("weapons/axe.toml", "damage = 9"), ("../../notes.toml", "secret = 2")];
    a.unsaved.replace(new.map(|(file, text)| (file.to_string(), text.into())).into());
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    assert_eq!(g.eval("return data('weapons/axe').damage").unwrap(), "9");
    let said = g.eval("return read(data, '../../notes')").unwrap();
    assert!(said.contains(WHY), "{said}");
    assert!(a.has("weapons/axe.toml") && a.text("weapons/axe.toml").unwrap().contains('9'));
    assert!(!a.has("../../notes.toml") && a.text("../../notes.toml").is_err());
}
