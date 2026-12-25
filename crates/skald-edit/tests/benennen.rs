//! Szenen, Skripte, Materialien und Prefabs umbenennen, kopieren und löschen, und alles, was sie beim Namen nennt.
mod hilfe;

use hilfe::Place;
use skald_edit::{Named, Project, Use};

const GAME: &str = "title = \"t\"\nstart = \"mill\"   # here\nheight = \"\"\n";
const MILL: &str = "[[entity]]\nname = \"mill\"\npaint = { stone = \"moss\" }\n\n[[prefab]]\nprefab = \"cart\"\n\n\
                    [[entity]]\ncollider = { shape = \"box\", material = \"moss\" }\n";
const INN: &str = "function start()\n    if world.scene == \"inn\" then world:load('mill') end\n    \
                   world:spawn{ prefab = \"cart\", pos = v3(0, 0, 0) }\n    print(\"mill\")\nend\n";
const MATERIALS: &str = "[stone]\nrough = 1\n\n# soft\n[moss]\nrough = 0.9\n[moss.a]\nset = \"moss\"\n";

fn game(name: &str) -> (Place, Project) {
    let g = Place::new(
        name,
        &[
            ("game.toml", GAME),
            ("scenes/mill.toml", MILL),
            ("scenes/mill/wood.toml", "[[entity]]\nname = \"log\"\n"),
            ("scenes/inn.toml", "[env]\n"),
            ("scripts/mill.luau", "local r = require(\"rules\")\n"),
            ("scripts/inn.luau", INN),
            ("scripts/rules.luau", "return {}\n"),
            ("bots/a.luau", "-- scene: mill\n-- time: 9\n"),
            ("pictures.toml", "[[picture]]\nname = \"mill\"\nscene = \"mill\"\n"),
            ("materials.toml", MATERIALS),
            ("prefabs/cart.toml", "[[entity]]\nmodel = \"cart\"\nparts.tip = {}\n"),
            ("scripts/parts/tip.luau", "return {}\n"),
        ],
    );
    let mut p = Project::new(g.game());
    p.open_scene("mill").unwrap();
    (g, p)
}
fn places(p: &Project, what: Named, name: &str) -> Vec<(String, u32, bool)> {
    p.uses(what, name).all.into_iter().map(|u| (u.file, u.line, u.sure)).collect()
}
fn sure(p: &Project, what: Named, name: &str) -> Vec<Use> {
    p.uses(what, name).sure().cloned().collect()
}
fn has(all: &[(String, u32, bool)], want: &[(&str, u32, bool)]) {
    let all: Vec<_> = all.iter().map(|(f, l, s)| (f.as_str(), *l, *s)).collect();
    assert_eq!(all, want);
}

#[test]
fn a_scene_moves_with_everything_that_leads_to_it() {
    let (g, mut p) = game("umbenennen");
    let all = places(&p, Named::Scene, "mill");
    has(
        &all,
        &[
            ("bots/a.luau", 1, true),
            ("game.toml", 2, true),
            ("pictures.toml", 2, false),
            ("pictures.toml", 3, true),
            ("scenes/mill.toml", 2, false),
            ("scripts/inn.luau", 2, true),
            ("scripts/inn.luau", 4, false),
        ],
    );
    let uses = sure(&p, Named::Scene, "mill");
    let log = p.find("mill", "log").unwrap();
    p.rename_asset(Named::Scene, "mill", "barn", &uses).unwrap();
    assert_eq!(p.info(log).unwrap().file, "scenes/barn/wood.toml");
    p.save().unwrap();
    assert!(!g.game().join("scenes/mill.toml").exists() && !g.game().join("scenes/mill").exists());
    assert!(!g.game().join("scripts/mill.luau").exists());
    assert_eq!(g.read("scripts/barn.luau"), "local r = require(\"rules\")\n");
    assert_eq!(g.read("game.toml"), GAME.replace("mill", "barn"));
    assert_eq!(g.read("bots/a.luau"), "-- scene: barn\n-- time: 9\n");
    assert!(
        g.read("scripts/inn.luau").contains("world:load('barn')") && g.read("scripts/inn.luau").contains("(\"mill\")")
    );
    // Ein Schritt zurück, auch nach dem Speichern
    p.undo().unwrap();
    p.save().unwrap();
    assert_eq!((g.read("scenes/mill.toml"), g.read("game.toml")), (MILL.into(), GAME.into()));
    assert!(!g.game().join("scenes/barn").exists() && !g.game().join("scripts/barn.luau").exists());
    p.redo().unwrap();
    p.save().unwrap();
    assert!(g.game().join("scenes/barn/wood.toml").exists() && !g.game().join("scenes/mill").exists());
}
#[test]
fn a_prefab_goes_into_a_folder_and_a_script_too() {
    let (g, mut p) = game("ordner");
    let uses = sure(&p, Named::Prefab, "cart");
    // `model = "cart"` meint das Modell
    assert_eq!(uses.iter().map(|u| u.file.as_str()).collect::<Vec<_>>(), ["scenes/mill.toml", "scripts/inn.luau"]);
    p.rename_asset(Named::Prefab, "cart", "yard/cart", &uses).unwrap();
    let uses = sure(&p, Named::Script, "rules");
    p.rename_asset(Named::Script, "rules", "lib/rules", &uses).unwrap();
    let uses = sure(&p, Named::Script, "parts/tip");
    assert!(p.rename_asset(Named::Script, "parts/tip", "tip", &uses).is_err());
    p.rename_asset(Named::Script, "parts/tip", "parts/tilt", &uses).unwrap();
    p.save().unwrap();
    assert!(g.read("scenes/mill.toml").contains("prefab = \"yard/cart\""));
    assert!(g.read("scripts/inn.luau").contains("prefab = \"yard/cart\""));
    assert_eq!(g.read("scripts/mill.luau"), "local r = require(\"lib/rules\")\n");
    assert!(g.read("prefabs/yard/cart.toml").contains("parts.tilt = {}"));
    // Das Skript einer Szene geht nur mit ihr
    assert!(p.rename_asset(Named::Script, "mill", "wheel", &[]).unwrap_err().to_string().contains("scene"));
}
#[test]
fn a_material_changes_its_name_and_its_file() {
    let (g, mut p) = game("stoff");
    let all = places(&p, Named::Material, "moss");
    // Am Körper ist es ein Stoff für Klang und Staub, bei `set` ein Bild
    has(&all, &[("materials.toml", 8, false), ("scenes/mill.toml", 3, true), ("scenes/mill.toml", 9, false)]);
    let uses = sure(&p, Named::Material, "moss");
    p.rename_asset(Named::Material, "moss", "lichen", &uses).unwrap();
    assert_eq!(p.text("materials.toml").unwrap(), MATERIALS.replace("[moss", "[lichen"));
    p.copy_asset(Named::Material, "lichen", "fern").unwrap();
    assert!(p.text("materials.toml").unwrap().ends_with("# soft\n[fern]\nrough = 0.9\n[fern.a]\nset = \"moss\"\n"));
    p.move_material("lichen", "materials/green.toml").unwrap();
    assert!(p.rename_asset(Named::Material, "lichen", "stone", &[]).is_err());
    // Links in `paint` steht, was das Modell mitbringt
    let uses = sure(&p, Named::Material, "stone");
    p.rename_asset(Named::Material, "stone", "rock", &uses).unwrap();
    p.save().unwrap();
    assert!(g.read("materials/green.toml").contains("[lichen]") && !g.read("materials.toml").contains("[lichen"));
    assert!(g.read("scenes/mill.toml").contains("paint = { rock = \"lichen\" }"));
}
#[test]
fn a_copy_leaves_the_original_alone_and_deleting_names_another() {
    let (g, mut p) = game("kopie");
    p.copy_asset(Named::Scene, "mill", "barn").unwrap();
    assert!(p.copy_asset(Named::Scene, "mill", "inn").is_err());
    p.save().unwrap();
    assert_eq!((g.read("scenes/barn.toml"), g.read("scenes/mill.toml")), (MILL.into(), MILL.into()));
    assert_eq!(g.read("scripts/barn.luau"), g.read("scripts/mill.luau"));
    // Die erste Szene des Spiels braucht einen Nachfolger
    assert!(p.delete_asset(Named::Scene, "mill", None, &[]).is_err());
    let before = p.steps().1;
    let uses = sure(&p, Named::Scene, "mill");
    p.delete_asset(Named::Scene, "mill", Some("barn"), &uses).unwrap();
    assert_eq!(p.steps().1, before + 1);
    p.save().unwrap();
    assert_eq!(g.read("game.toml"), GAME.replace("mill", "barn"));
    assert!(!g.game().join("scenes/mill").exists() && !g.game().join("scripts/mill.luau").exists());
    // Danach darf eine neue so heißen
    g.write("scenes/mill.toml", "[env]\n");
    p.open_scene("mill").unwrap();
    assert_eq!(p.text("scenes/mill.toml").unwrap(), "[env]\n");
}
#[test]
fn a_place_that_changed_in_the_meantime_is_not_overwritten() {
    let (_g, mut p) = game("inzwischen");
    let uses = sure(&p, Named::Scene, "mill");
    p.open("game.toml").unwrap();
    p.set_text("game.toml", &format!("# new\n{GAME}")).unwrap();
    assert!(p.rename_asset(Named::Scene, "mill", "barn", &uses).unwrap_err().to_string().contains("changed"));
    assert!(p.text("scenes/mill.toml").is_some() && p.text("scenes/barn.toml").is_none());
}
#[test]
fn everything_with_a_name_is_found_in_its_folder_too() {
    let (_g, mut p) = game("namen");
    assert_eq!(p.named(Named::Scene), ["inn", "mill"]);
    assert_eq!(p.named(Named::Script), ["inn", "mill", "parts/tip", "rules"]);
    assert_eq!(p.named(Named::Material), ["moss", "stone"]);
    p.copy_asset(Named::Prefab, "cart", "farm/cart").unwrap();
    assert_eq!(p.named(Named::Prefab), ["cart", "farm/cart"]);
    p.undo();
    assert_eq!(p.named(Named::Prefab), ["cart"]);
}
#[test]
fn a_scene_that_stays_out_of_the_finished_game_is_not_forgotten() {
    let (g, mut p) = game("left-out");
    p.open("game.toml").unwrap();
    p.bring("inn", true).unwrap();
    assert_eq!(p.text("game.toml").unwrap(), GAME);
    p.bring("inn", false).unwrap();
    p.bring("inn", false).unwrap();
    assert_eq!(p.left_out(), ["inn"]);
    p.save().unwrap();
    let uses = sure(&p, Named::Scene, "inn");
    p.rename_asset(Named::Scene, "inn", "pub", &uses).unwrap();
    assert_eq!(p.left_out(), ["pub"]);
    p.save().unwrap();
    assert!(g.read("game.toml").contains("leave_out = [\"pub\"]"));
    let uses = sure(&p, Named::Scene, "pub");
    p.delete_asset(Named::Scene, "pub", Some("mill"), &uses).unwrap();
    assert!(p.left_out().is_empty());
    p.undo();
    p.delete_asset(Named::Scene, "pub", None, &[]).unwrap();
    assert!(p.left_out().is_empty());
}
