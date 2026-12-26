use super::*;
use crate::{Named, json};
use skald_packages::Packages;
use std::fs;

const DEMO: &str = "script = \"scripts/lamps/demo.luau\"\n\n[[entity]]\nname = \"post\"\nmodel = \"post\"\n";
const MORE: &str = "[[entity]]\nname = \"second\"\nmodel = \"post\"\n";
const FILES: [(&str, &str); 6] = [
    ("game.toml", "title = \"t\"\nstart = \"s\"\n[packages]\nlamps = \"1\"\n"),
    ("scenes/s.toml", ""),
    ("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n"),
    ("packages/lamps/scenes/demo.toml", DEMO),
    ("packages/lamps/scenes/demo/more.toml", MORE),
    ("packages/lamps/scripts/demo.luau", "function start() end\n"),
];

struct Place(PathBuf);
impl Place {
    fn new(name: &str) -> (Self, Project) {
        let dir = std::env::temp_dir().join(format!("skald-brought-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let place = Self(dir);
        FILES.iter().for_each(|(f, t)| place.write(f, t));
        let mut p = Project::new(&place.0);
        let wanted = toml::from_str("lamps = \"1\"").unwrap();
        p.packs = Packages::load(&place.0, &place.0, &wanted).unwrap();
        p.open_scene("lamps/demo").unwrap();
        (place, p)
    }
    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap()
    }
}
impl Drop for Place {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn the_scene_of_a_package_is_read_with_its_parts() {
    let (place, mut p) = Place::new("read");
    assert_eq!(p.scene_files("lamps/demo"), ["scenes/lamps/demo.toml", "scenes/lamps/demo/more.toml"]);
    assert!(p.find("lamps/demo", "post").is_some() && p.find("lamps/demo", "second").is_some());
    assert!(p.has("scripts/lamps/demo.luau") && !p.has("scripts/lamps/other.luau"));
    assert_eq!(p.named(Named::Scene), ["s"]);
    place.write("packages/lamps/scenes/demo.toml", &DEMO.replace("\"post\"\nmodel", "\"first\"\nmodel"));
    assert_eq!(p.refresh().unwrap().files, ["scenes/lamps/demo.toml"]);
    assert!(p.find("lamps/demo", "first").is_some() && !p.is_dirty());
}
#[test]
fn a_package_is_not_changed_from_a_game() {
    let (place, mut p) = Place::new("spare");
    let post = p.find("lamps/demo", "post").unwrap();
    let text = p.text("scenes/lamps/demo.toml");
    let e = p.set(post, "pos", json!([1, 2, 3])).unwrap_err().to_string();
    assert!(e.contains("belongs to the package 'lamps'"), "{e}");
    p.begin("Move");
    assert!(p.set(post, "pos", json!([1, 2, 3])).is_err());
    assert!(p.delete(&[post.into()]).is_err());
    p.commit();
    assert!(p.rename_asset(Named::Scene, "lamps/demo", "mine", &[]).is_err());
    assert_eq!((p.text("scenes/lamps/demo.toml"), p.is_dirty(), p.steps().1), (text, false, 0));
    p.save().unwrap();
    assert_eq!(place.read("packages/lamps/scenes/demo.toml"), DEMO);
    assert!(!place.0.join("scenes/lamps").exists());
}
#[test]
fn a_file_of_a_package_is_not_moved_and_not_deleted() {
    let (_place, p) = Place::new("stay");
    let demo = "scenes/lamps/demo.toml".to_string();
    let refused = |plan: crate::Plan| plan.moves.is_empty() && plan.refusals[0].contains("belongs to a package");
    assert!(refused(p.plan_move(&[(demo.clone(), "scenes/mine.toml".into())])));
    assert!(refused(p.plan_delete(&[demo], None)));
}
#[test]
fn a_copy_belongs_to_the_game() {
    let (place, mut p) = Place::new("copy");
    p.copy_asset(Named::Scene, "lamps/demo", "mine").unwrap();
    let post = p.find("mine", "post").unwrap();
    p.set(post, "pos", json!([1, 2, 3])).unwrap();
    p.save().unwrap();
    let mine = place.read("scenes/mine.toml");
    assert!(mine.contains("pos = [1, 2, 3]") && mine.contains("\"scripts/mine.luau\""), "{mine}");
    assert_eq!(place.read("scenes/mine/more.toml"), MORE);
    assert_eq!(place.read("scripts/mine.luau"), "function start() end\n");
    assert_eq!(place.read("packages/lamps/scenes/demo.toml"), DEMO);
}
#[test]
fn a_game_may_replace_a_script_of_a_package() {
    let (place, mut p) = Place::new("replace");
    p.create("scripts/lamps/demo.luau").unwrap();
    p.set_text("scripts/lamps/demo.luau", "return 1\n").unwrap();
    p.save().unwrap();
    assert_eq!(place.read("scripts/lamps/demo.luau"), "return 1\n");
    p.set_text("scripts/lamps/demo.luau", "return 2\n").unwrap();
    assert!(p.is_dirty());
}
