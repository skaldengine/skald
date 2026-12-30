mod support;

use skald_asset::{MeshInfo, RawMesh, Vertex, pack_normal};
use skald_core::assets::{Assets, Start};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime},
};
use support::{game, place};

fn floor(size: f32) -> RawMesh {
    let corner = |x: f32, z: f32| Vertex { pos: [x, 0.0, z], normal: pack_normal(glam::Vec3::Y), ..Default::default() };
    RawMesh {
        vertices: vec![corner(0.0, 0.0), corner(0.0, size), corner(size, size), corner(size, 0.0)],
        indices: vec![0, 1, 2, 0, 2, 3],
        tri_material: vec![0; 2],
        materials: vec!["stone".into()],
        ..Default::default()
    }
}
fn set_back(file: &Path, seconds: u64) {
    let then = SystemTime::now() - Duration::from_secs(seconds);
    fs::File::options().write(true).open(file).unwrap().set_modified(then).unwrap();
}
fn prepared(a: &Assets, name: &str, size: f32, seconds: u64) -> PathBuf {
    let out = a.cook.cooked.join(format!("{name}.skm"));
    fs::create_dir_all(out.parent().unwrap()).unwrap();
    floor(size).cook(&[], &[]).unwrap().save(&out).unwrap();
    set_back(&out, seconds);
    out
}
fn index(name: &str) -> PathBuf {
    place(name).join("cache/cooked/t/heads.index")
}
fn begin(a: &Assets) -> Arc<Start> {
    a.cook.start().unwrap()
}
fn same(a: &MeshInfo, b: &MeshInfo) -> bool {
    format!("{a:?}") == format!("{b:?}")
}
fn town(name: &str) -> Assets {
    let a = game(name, &[("scenes/s.toml", ""), ("scripts/s.luau", "")]);
    (0..20).for_each(|k| drop(prepared(&a, &format!("land_valley_{k}_0000000{}", k % 10), 1.0 + k as f32, 100)));
    a
}
fn all(a: &Assets) -> Vec<MeshInfo> {
    (0..20).map(|k| a.cook.mesh_info(&format!("land_valley_{k}_0000000{}", k % 10)).unwrap()).collect()
}

#[test]
fn the_second_start_opens_no_model() {
    let a = town("second");
    let plain = all(&a);
    assert!(!index("second").exists(), "only a start writes the index");
    let first = begin(&a);
    assert!(all(&a).iter().zip(&plain).all(|(a, b)| same(a, b)));
    assert_eq!(first.opened(), 20);
    drop(first);
    let made = fs::metadata(index("second")).unwrap().modified().unwrap();
    let second = begin(&a);
    assert!(all(&a).iter().zip(&plain).all(|(a, b)| same(a, b)), "what the index says is what the files say");
    assert_eq!(second.opened(), 0);
    drop(second);
    assert_eq!(fs::metadata(index("second")).unwrap().modified().unwrap(), made, "nothing new, nothing written");
}
#[test]
fn a_model_that_changed_while_the_program_was_closed_is_read_again() {
    let a = town("changed");
    let read = |opened: usize| {
        let s = begin(&a);
        let i = all(&a);
        assert_eq!(s.opened(), opened);
        i
    };
    read(20);
    prepared(&a, "land_valley_3_00000003", 50.0, 90);
    assert!(read(1)[3].max.x > 49.0);
    let old = a.cook.cooked.join("land_valley_4_00000004.skm");
    fs::copy(a.cook.cooked.join("land_valley_3_00000003.skm"), &old).unwrap();
    set_back(&old, 100);
    assert!(read(1)[4].max.x > 49.0, "an older file came back");
    prepared(&a, "land_valley_5_00000005", 60.0, 0);
    assert!(read(1)[5].max.x > 59.0);
    set_back(&a.cook.cooked.join("land_valley_5_00000005.skm"), 80);
    read(1);
    read(0);
}
#[test]
fn an_index_that_is_gone_or_broken_or_from_another_version_is_made_again() {
    let a = town("broken");
    let plain = all(&a);
    let file = index("broken");
    let read = |opened: usize| {
        let s = begin(&a);
        assert!(all(&a).iter().zip(&plain).all(|(a, b)| same(a, b)));
        assert_eq!(s.opened(), opened);
    };
    read(20);
    let good = fs::read(&file).unwrap();
    let text = String::from_utf8(zstd::decode_all(&good[..]).unwrap()).unwrap();
    let other = text.replacen("\"form\":1", "\"form\":0", 1);
    assert_ne!(text, other);
    let mut bent = good.clone();
    let mid = bent.len() / 2;
    bent[mid] ^= 0x10;
    let half = good[..mid].to_vec();
    for bad in [vec![], b"no index".to_vec(), half, bent, zstd::encode_all(other.as_bytes(), 1).unwrap()] {
        fs::write(&file, bad).unwrap();
        read(20);
        read(0);
    }
    fs::remove_file(&file).unwrap();
    read(20);
    read(0);
}
#[test]
fn two_programs_on_one_folder_do_not_disturb_each_other() {
    let a = town("two");
    let b = Assets::open(&skald_core::files::Workspace::flat(place("two")), "t").unwrap();
    let (one, other) = (begin(&a), begin(&b));
    assert_eq!(all(&a).len() + all(&b).len(), 40);
    assert_eq!((one.opened(), other.opened()), (20, 20));
    drop(one);
    drop(other);
    let again = begin(&b);
    all(&b);
    assert_eq!(again.opened(), 0);
    let left: Vec<_> = fs::read_dir(index("two").parent().unwrap()).unwrap().map(|f| f.unwrap().file_name()).collect();
    assert_eq!(left, ["heads.index"]);
}
#[test]
fn models_that_are_gone_leave_the_index() {
    let a = town("gone");
    let out = prepared(&a, "old", 1.0, 100);
    let size = |more: &str| {
        let _start = begin(&a);
        a.cook.mesh_info(more).unwrap();
        all(&a);
    };
    size("old");
    fs::remove_file(out).unwrap();
    prepared(&a, "new", 1.0, 100);
    size("new");
    let text = String::from_utf8(zstd::decode_all(&fs::read(index("gone")).unwrap()[..]).unwrap()).unwrap();
    assert!(text.contains("\"new.skm\"") && !text.contains("\"old.skm\""), "{text}");
}
#[test]
fn a_start_finds_the_same_files_as_any_other_time() {
    let a = town("files");
    let game = place("files").join("games/t/models");
    let art = place("files").join("cache/art/models");
    for (dir, name) in [(&game, "Chair"), (&game, "deep/er/table"), (&art, "lamp"), (&game, "odd name")] {
        let raw = dir.join(format!("{name}.skraw"));
        fs::create_dir_all(raw.parent().unwrap()).unwrap();
        floor(2.0).save(&raw).unwrap();
        prepared(&a, name, 9.0, 100);
    }
    let names =
        ["Chair", "chair", "deep/er/table", "lamp", "odd name", "nothing", "nothing#0", "land_valley_1_00000001"];
    let ask = || names.map(|n| (a.cook.mesh_files(n), a.cook.has_mesh(n)));
    let plain = ask();
    let start = begin(&a);
    assert_eq!(ask(), plain);
    assert!(!a.cook.has_mesh("late"));
    prepared(&a, "late", 1.0, 100);
    assert!(a.cook.has_mesh("late"), "a model that is prepared during the start");
    floor(3.0).save(&game.join("later.skraw")).unwrap();
    assert!(a.cook.mesh_info("later").unwrap().max.x > 2.9);
    drop(start);
    floor(4.0).save(&game.join("land_valley_1_00000001.skraw")).unwrap();
    assert!(
        a.cook.mesh_info("land_valley_1_00000001").unwrap().max.x > 3.9,
        "after the start everything is asked anew"
    );
}
