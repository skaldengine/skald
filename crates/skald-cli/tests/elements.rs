#[path = "elements/car.rs"]
mod car;
#[path = "elements/yard.rs"]
mod yard;

use skald_start::Once;
use std::{
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
};

struct Project(PathBuf, Arc<Once>);
impl Project {
    fn at(name: &str) -> PathBuf {
        let top = std::env::temp_dir().join(format!("skald-elements-{}-{name}", std::process::id()));
        std::fs::remove_dir_all(&top).ok();
        std::fs::create_dir_all(&top).unwrap();
        top.join("cellar")
    }
    fn new(name: &str, kind: &str) -> Self {
        let p = Self(Self::at(name), Once::shared());
        let kind = skald_start::kind(kind).unwrap();
        skald_start::create_with(&p.0, "cellar", kind, &|dir, kind| p.1.assets(dir, kind)).unwrap();
        p
    }
    fn with(self, package: &str) -> Self {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages").join(package);
        assert!(from.is_dir(), "packages/{package} is missing. Run: python scripts/packages.py");
        for f in files(&from) {
            let to = self.0.join("packages").join(package).join(f.strip_prefix(&from).unwrap());
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::copy(f, to).unwrap();
        }
        self
    }
    fn cellar(name: &str) -> Self {
        let p = Self(Self::at(name), Once::shared());
        p.1.assets(&p.0, skald_start::kind("empty").unwrap()).unwrap();
        copy(&steps("game"), &p.0);
        p
    }
    fn run(&self, file: &str, more: &[&str]) -> String {
        self.run_on("--no-gpu", file, more)
    }
    fn run_on(&self, card: &str, file: &str, more: &[&str]) -> String {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut c = Command::new(env!("CARGO_BIN_EXE_skald"));
        c.current_dir(&self.0)
            .env("SKALD_HOME", home)
            .env("APPDATA", self.0.parent().unwrap().join("user"))
            .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["edit", card, "--script"])
            .arg(steps(file))
            .args(more);
        if std::env::var_os("SKALD_ACCEPT").is_some() {
            c.arg("--accept");
        }
        let out = c.output().unwrap();
        let [said, wrong] = [&out.stdout, &out.stderr].map(|b| String::from_utf8_lossy(b).into_owned());
        assert!(out.status.success(), "{file}\n{said}{wrong}");
        said
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        std::fs::remove_dir_all(self.0.parent().unwrap()).ok();
    }
}
fn steps(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/elements").join(file)
}
fn files(dir: &Path) -> Vec<PathBuf> {
    let all = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    all.flat_map(|p| if p.is_dir() { files(&p) } else { vec![p] }).collect()
}
fn copy(from: &Path, to: &Path) {
    for f in files(from) {
        let p = to.join(f.strip_prefix(from).unwrap());
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, std::fs::read_to_string(f).unwrap().replace("\r\n", "\n")).unwrap();
    }
}

#[test]
fn a_thing_is_moved_doubled_deleted_and_every_comment_stays() {
    Project::cellar("edit").run("edit.json", &[]);
}
#[test]
fn undo_goes_back_through_several_files() {
    Project::cellar("files").run("files.json", &[]);
}
#[test]
fn playing_leaves_the_scene_as_it_was() {
    Project::cellar("play").run("play.json", &[]);
}
#[test]
fn a_click_beside_a_line_stops_the_script_there_and_shows_its_values() {
    Project::cellar("debug").run("debug.json", &[]);
}
#[test]
fn a_click_in_the_picture_selects_what_is_there() {
    Project::cellar("pick").run("pick.json", &[]);
}
#[test]
fn eye_lock_symbols_and_grips_have_names() {
    Project::cellar("marks").run("marks.json", &[]);
}
#[test]
fn a_game_is_kept_changed_and_brought_back() {
    Project::cellar("versions").run("versions.json", &[]);
}
#[test]
fn a_server_is_checked_and_built_without_a_graphics_card() {
    let game = Project::cellar("build");
    let mut program = vec![0; 64];
    program[..4].copy_from_slice(b"\x7fELF");
    program[18] = 62;
    program.extend_from_slice(skald_server::MARK.as_bytes());
    std::fs::create_dir_all(game.0.join("cache")).unwrap();
    std::fs::write(game.0.join("cache/own-server"), program).unwrap();
    std::fs::write(game.0.join("net.toml"), "players = 4\n").unwrap();
    game.run("build.json", &[]);
    let all = files(&game.0.join("dist"));
    for name in ["server", "base.skp", "README.txt"] {
        assert!(all.iter().any(|f| f.ends_with(name)), "{name} is missing in {all:?}");
    }
}
#[test]
fn what_the_check_finds_leads_to_the_file() {
    let game = Project::cellar("wrong");
    std::fs::write(game.0.join("scripts/attic.luau"), "function tick(dt\nend\n").unwrap();
    game.run("wrong.json", &[]);
}
#[test]
fn a_package_is_made_taken_into_the_game_and_out_again() {
    let game = Project::cellar("packages");
    let script = game.0.join("scripts/attic.luau");
    let text = std::fs::read_to_string(&script).unwrap();
    std::fs::write(script, text + "\n-- \"lanterns/post\"\n").unwrap();
    game.run("packages.json", &[]);
}
#[test]
fn everything_is_found() {
    Project::cellar("search").run("search.json", &[]);
}
#[test]
fn the_library_shows_drags_and_renames() {
    Project::cellar("library").run("library.json", &[]);
}
#[test]
fn a_model_goes_from_the_files_into_the_scene_and_back_as_a_prefab() {
    Project::cellar("carry").run("carry.json", &[]);
}
#[test]
fn the_tools_and_layouts_answer_to_their_keys() {
    Project::cellar("tools").run("tools.json", &[]);
}
#[test]
fn what_a_package_brings_goes_into_the_scene_and_stays_as_it_is() {
    let p = Project::cellar("packs");
    copy(&steps("lanterns"), &p.0);
    let models = p.0.join("packages/lanterns/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::copy(p.0.join("models/cube.skraw"), models.join("post.skraw")).unwrap();
    p.run("packs.json", &[]);
}
#[test]
fn every_panel_shows_what_it_did() {
    Project::new("panels", "story").run("panels.json", &[]);
}
#[test]
fn both_panels_for_2d_show_what_they_did() {
    Project::new("flat", "platformer2d").with("platformer").run("flat.json", &[]);
}
#[test]
fn a_menu_is_built_by_clicks_and_taken_back_step_by_step() {
    Project::cellar("screens").run("screens.json", &[]);
}
#[test]
fn blocks_are_carried_in_the_list_and_the_entries_of_a_sample_are_fields() {
    let game = Project::cellar("basket");
    std::fs::create_dir_all(game.0.join("screens")).unwrap();
    let basket = std::fs::read_to_string(steps("basket.toml")).unwrap().replace("\r\n", "\n");
    std::fs::write(game.0.join("screens/basket.toml"), basket).unwrap();
    game.run("basket.json", &[]);
}
#[test]
fn a_block_leaves_its_row_with_one_click_and_comes_back() {
    let game = Project::cellar("free");
    std::fs::create_dir_all(game.0.join("screens")).unwrap();
    let basket = std::fs::read_to_string(steps("basket.toml")).unwrap().replace("\r\n", "\n");
    std::fs::write(game.0.join("screens/basket.toml"), basket.replace("[[preview", "# Samples\n[[preview")).unwrap();
    game.run("free.json", &[]);
}
#[test]
fn a_menu_is_tried_with_values_and_texts_of_its_own() {
    let game = Project::cellar("stall");
    std::fs::create_dir_all(game.0.join("screens")).unwrap();
    std::fs::copy(steps("stall.toml"), game.0.join("screens/stall.toml")).unwrap();
    game.run("stall.json", &[]);
}
#[test]
fn a_2d_game_gets_its_menus_by_clicks_and_is_played_from_the_first_to_the_last() {
    Project::new("menus", "topdown2d").run("menus.json", &["--size", "1366x768"]);
}
#[test]
fn objects_of_a_2d_scene_have_grips_for_body_and_light() {
    let game = Project::new("grove", "platformer2d").with("platformer");
    copy(&steps("grove"), &game.0);
    game.run("grove.json", &["--scene", "grove", "--size", "1366x768"]);
}
#[test]
fn a_project_opens_from_the_first_window() {
    Project::cellar("front").run("front.json", &["--projects"]);
}
#[test]
fn a_project_is_made_renamed_and_closed() {
    Project::cellar("project").run("../editor/project.json", &["--projects"]);
}
#[test]
fn the_bar_of_the_editor_closes_the_window_and_asks_what_to_do_with_changes() {
    Project::cellar("bar").run("bar.json", &["--bar", "--size", "1920x1080"]);
    Project::cellar("bar_narrow").run("bar_narrow.json", &["--bar", "--size", "800x600"]);
    Project::cellar("bar_front").run("bar_front.json", &["--bar", "--projects", "--size", "1240x800"]);
}
#[test]
fn frames_at_rest_are_counted() {
    let said = Project::cellar("rest").run("rest.json", &[]);
    let v: serde_json::Value = serde_json::from_str(&said).unwrap();
    let all = v["rest"].as_array().unwrap();
    assert_eq!(all.len(), 3, "{said}");
    for (nr, r) in all.iter().enumerate() {
        writeln!(std::io::stderr(), "The editor at rest: {r}").unwrap();
        let [scene, surface, wakes] = ["scene", "surface", "wakes"].map(|k| r[k].as_u64().unwrap());
        assert!(surface <= 10, "{r}");
        if nr < 2 {
            assert!(scene == 0 && wakes < 20, "{r}");
        } else {
            assert!((500..=610).contains(&scene), "{r}");
        }
    }
}
#[test]
fn the_picture_follows_as_long_as_something_is_dragged() {
    let said = Project::cellar("drawn").run("drawn.json", &[]);
    let v: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert!(v["drawn"].as_u64().unwrap() > 600, "{said}");
}
#[test]
fn everything_that_can_be_clicked_has_a_name() {
    let all = files(&steps("")).into_iter().filter(|p| p.extension().is_some_and(|x| x == "txt"));
    for p in all {
        let t = std::fs::read_to_string(&p).unwrap();
        let bare: Vec<_> = t.lines().filter(|l| l.contains("(no name)")).collect();
        assert!(bare.is_empty(), "{}:\n{}", p.display(), bare.join("\n"));
    }
}
#[test]
fn a_small_game_is_made_by_clicks_from_the_first_window_to_the_last_check() {
    Project::cellar("first_game").run("first_game.json", &["--projects", "--size", "1366x768"]);
}
#[test]
fn the_small_game_loads_and_draws_everything_that_a_graphics_card_would() {
    let said =
        Project::cellar("first_paper").run_on("--paper", "first_game.json", &["--projects", "--size", "1366x768"]);
    assert!(said.contains("first_new.png"), "{said}");
}
#[test]
fn the_guide_to_the_first_game_shows_what_the_clicks_type() {
    let page = include_str!("../../../docs/en/first-game-editor.md").replace("\r\n", "\n");
    let steps: Vec<serde_json::Value> = serde_json::from_str(include_str!("elements/first_game.json")).unwrap();
    let typed = steps.iter().filter_map(|s| s["type"].as_str()).filter(|t| t.contains('\n'));
    let missing: Vec<_> = typed.filter(|t| !page.contains(t.trim_end())).collect();
    assert!(missing.is_empty(), "docs/en/first-game-editor.md does not show this script:\n{}", missing.join("\n"));
}
