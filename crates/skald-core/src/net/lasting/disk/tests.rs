use super::{
    super::people::{Rank, Spot},
    *,
};
use serde_json::json;

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("skald_world_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    d
}
/// Eine Sicherung, wie der Thread sie schreibt: Gold in der Truhe und in der Tasche
fn keep(desk: &mut Desk, count: u64, chest: i32, bag: i32) -> Result<()> {
    let kept = json!({ "gold": bag });
    let place = Some(Spot { scene: "hall".into(), pos: [1.0, 0.0, 2.0], yaw: 90.0 });
    let ada = Person { name: "Ada".into(), rank: Rank::Host, kept, place, ..Default::default() };
    let shot = Shot::plain("hall", json!({ "chest": chest }));
    desk.keep(Parcel { head: Head { count, ..Default::default() }, shot, people: vec![([7; 16], ada)] })
}
fn desk(dir: &Path) -> Desk {
    Desk { dir: dir.into(), album: Album::default(), done: 0, torn: false }
}
/// Was zusammen auf der Platte liegt
fn gold(dir: &Path) -> (i64, i64) {
    let (den, found) = Den::open(dir).unwrap();
    drop(den);
    let chest = found.world.map_or(-1, |w| w.store["chest"].as_i64().unwrap());
    (chest, found.people.get(&[7; 16]).map_or(-1, |p| p.kept["gold"].as_i64().unwrap()))
}
#[test]
fn a_crash_never_leaves_the_world_and_its_people_apart() {
    let d = folder("crash");
    fs::create_dir_all(players(&d)).unwrap();
    let mut k = desk(&d);
    keep(&mut k, 1, 10, 0).unwrap();
    keep(&mut k, 2, 6, 4).unwrap();
    assert_eq!(gold(&d), (6, 4));
    // Mitten in der dritten: Ada steht schon da, die Welt noch nicht
    let old = fs::read_to_string(world(&d)).unwrap();
    keep(&mut k, 3, 0, 10).unwrap();
    fs::write(world(&d), &old).unwrap();
    fs::remove_file(backup(&world(&d))).unwrap();
    assert_eq!(gold(&d), (6, 4));
    // Auch beim zweiten Öffnen, und danach geht es ganz normal weiter
    assert_eq!(gold(&d), (6, 4));
    let mut k = Desk { done: 2, ..desk(&d) };
    keep(&mut k, 3, 1, 9).unwrap();
    assert_eq!(gold(&d), (1, 9));
    // Eine beschädigte Welt: die Fassung davor, und die Leute von damals
    fs::write(world(&d), "nonsense").unwrap();
    assert_eq!(gold(&d), (6, 4));
    let _ = fs::remove_dir_all(&d);
}
#[test]
fn who_came_after_the_last_save_is_new_again() {
    let d = folder("new");
    fs::create_dir_all(players(&d)).unwrap();
    let mut k = desk(&d);
    let nobody = Shot::plain("hall", json!({ "chest": 3 }));
    k.keep(Parcel { head: Head { count: 1, ..Default::default() }, shot: nobody, people: vec![] }).unwrap();
    let old = fs::read_to_string(world(&d)).unwrap();
    keep(&mut k, 2, 0, 3).unwrap();
    fs::write(world(&d), old).unwrap();
    assert_eq!(gold(&d), (3, -1));
    // Ohne Welt bleiben die Leute: eine neue Welt für alle, die man schon kennt
    keep(&mut Desk { done: 1, ..desk(&d) }, 2, 0, 3).unwrap();
    fs::remove_file(world(&d)).unwrap();
    let _ = fs::remove_file(backup(&world(&d)));
    assert_eq!(gold(&d), (-1, 3));
    let _ = fs::remove_dir_all(&d);
}
#[test]
fn a_world_has_one_program_and_one_key() {
    let d = folder("lock");
    let (den, found) = Den::open(&d).unwrap();
    let e = Den::open(&d).map(drop).unwrap_err().to_string();
    assert!(e.contains("already runs"), "{e}");
    drop(den);
    let (_den, again) = Den::open(&d).unwrap();
    assert!(again.pair.private == found.pair.private && again.pair.public == found.pair.public);
    assert!(again.world.is_none() && again.people.is_empty() && again.count == 0);
    drop(_den);
    let _ = fs::remove_dir_all(&d);
}
