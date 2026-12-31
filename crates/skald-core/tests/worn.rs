mod support;

use skald_asset::MeshInfo;
use skald_core::assets::Assets;
use std::sync::Arc;
use support::game;

const MATERIALS: &str = "[tar]\nshader = \"road\"\n[mud]\nshader = \"soil\"\n[leaf]\nshader = \"wood\"\n\
                         [ore]\nshader = \"mine\"\n[ice]\nshader = \"ice:thin\"\n[wall]\na = { set = \"\" }\n";

fn set(name: &str, files: &[(&str, &str)]) -> Assets {
    let base = [("materials.toml", MATERIALS), ("scripts/s.luau", ""), ("scripts/pit.luau", "")];
    let mut a = game(name, &[&base[..], files].concat());
    for (model, mats) in [("street", &["tar", "wall"][..]), ("tree", &["leaf"]), ("rock", &["ore"])] {
        let materials = mats.iter().map(|m| m.to_string()).collect();
        a.models.insert(model.into(), Arc::new(MeshInfo { materials, ..Default::default() }));
    }
    a
}
fn worn(a: &Assets, scene: &str) -> (Vec<String>, bool) {
    let w = a.worn_by(scene, &[]).unwrap();
    (w.shaders.into_iter().collect(), w.alone)
}

#[test]
fn a_scene_wears_what_its_things_wear() {
    let s = "[[entity]]\nmodel = \"street\"\n[[place]]\nmodel = \"tree\"\nrows = \"\"\"\n0 0 0\n\"\"\"\n";
    let pit = "[[entity]]\nmodel = \"rock\"\n[[entity]]\nmodel = \"street\"\npaint = { tar = \"mud\" }\n";
    let menu = ("scenes/menu.toml", "[canvas]\n");
    let a = set("worn_scenes", &[("scenes/s.toml", s), ("scenes/pit.toml", pit), menu]);
    assert_eq!(worn(&a, "s"), (vec!["road".into(), "wood".into()], false));
    assert_eq!(worn(&a, "pit"), (vec!["mine".into(), "soil".into()], false), "the road is painted over");
    let a = set("worn_alone", &[("scenes/s.toml", s), menu]);
    assert!(worn(&a, "s").1, "a menu in 2D is no other scene");
}
#[test]
fn what_only_a_script_or_a_prefab_brings_counts_once_it_is_named() {
    let s = "preload = [\"ice\", \"cairn\"]\n";
    let cairn = "[[entity]]\nmodel = \"rock\"\n";
    let a = set("worn_named", &[("scenes/s.toml", s), ("prefabs/cairn.toml", cairn)]);
    assert_eq!(worn(&a, "s").0, ["ice:thin", "mine"]);
}
#[test]
fn a_scene_knows_what_lies_on_the_ground_of_its_land() {
    let land = |shader: &str| {
        format!(
            "size = 64\nbase = 2\n[[ground]]\nname = \"soil\"\nmaterial = {{ set = \"\", shader = \"{shader}\" }}\n"
        )
    };
    let (hill, dale) = (land("loam"), land("ash"));
    let s = "land = \"hill\"\n[[entity]]\nmodel = \"tree\"\n";
    let scenes = [("scenes/s.toml", s), ("scenes/pit.toml", "land = \"dale\"\n")];
    let a = set(
        "worn_land",
        &[scenes[0], scenes[1], ("lands/hill.toml", hill.as_str()), ("lands/dale.toml", dale.as_str())],
    );
    let of = |scene: &str| a.worn_by(scene, &[]).unwrap();
    assert_eq!(of("s").grounds.into_iter().collect::<Vec<_>>(), ["loam"]);
    assert_eq!(worn(&a, "s").0, ["wood"]);
    assert_eq!(of("pit").grounds.into_iter().collect::<Vec<_>>(), ["ash"]);
}
#[test]
fn a_world_of_zones_is_one_scene() {
    let s = "[[entity]]\nmodel = \"street\"\n[[zone]]\nscene = \"pit\"\npos = [90, 0, 0]\nsize = [10, 10]\n";
    let a = set("worn_zones", &[("scenes/s.toml", s), ("scenes/pit.toml", "[[entity]]\nmodel = \"rock\"\n")]);
    assert_eq!(worn(&a, "s"), (vec!["mine".into(), "road".into()], true));
    assert_eq!(worn(&a, "pit").0, ["mine"]);
}
