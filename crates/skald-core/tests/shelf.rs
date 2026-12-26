use serde_json::{Map, Value, json};
use skald_core::{
    files::{
        personal::user_dir,
        user::{self, Change, Kept, Shelf},
    },
    net::Memory,
    save::{Head, Saves},
    settings::Settings,
};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

type Files = BTreeMap<String, Kept>;
static ONE: Mutex<()> = Mutex::new(());

fn page(files: Files) -> Arc<Mutex<Files>> {
    let heard = Arc::new(Mutex::new(files.clone()));
    let there = heard.clone();
    let shelf = Shelf::new(files, move |c| {
        let mut all = there.lock().unwrap();
        match c {
            Change::Put(n, k) => drop(all.insert(n.into(), k.clone())),
            Change::Gone(n) => drop(all.remove(n)),
        }
    });
    user::on(Box::new(shelf));
    heard
}
fn kept(heard: &Mutex<Files>) -> Files {
    heard.lock().unwrap().clone()
}
fn saves(dir: &Path) -> Arc<Saves> {
    let s = Arc::new(Saves::default());
    s.open(dir);
    s
}
fn store(gold: i32) -> Map<String, Value> {
    json!({ "gold": gold }).as_object().unwrap().clone()
}

#[test]
fn a_game_goes_on_from_the_bytes_that_the_page_kept() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let heard = page(Files::new());
    let home = user_dir("mill:2").unwrap();
    let (dir, prefs) = (home.join("saves"), home.join("settings.toml"));
    let s = saves(&dir);
    s.write("one", Head { name: "Camp".into(), ..Default::default() }, store(1)).unwrap();
    s.write("one", Head { name: "Mill".into(), ..Default::default() }, store(2)).unwrap();
    s.set_picture("one", [2, 1], vec![255, 0, 0, 255, 0, 0, 255, 255]);
    s.keep("feats", json!(["first"]));
    s.finish();
    assert!(!s.failed());
    let mut settings = Settings::builtin();
    settings.set("picture.gamma", 1.1f64.into()).unwrap();
    settings.write(&prefs).unwrap();

    let mut files = kept(&heard);
    let names = ["saves/one.bak", "saves/one.png", "saves/one.save", "saves/profile/player.save", "settings.toml"];
    assert_eq!(files.keys().cloned().collect::<Vec<_>>(), names.map(|n| format!("mill_2/{n}")));

    page(files.clone());
    let s = saves(&dir);
    let (head, have) = s.load("one").unwrap();
    assert_eq!((head.name.as_str(), have), ("Mill", store(2)));
    assert_eq!(s.picture("one").unwrap().size, [2, 1]);
    assert_eq!(s.kept("feats"), Some(json!(["first"])));
    let mut again = Settings::builtin();
    assert_eq!(again.read(&prefs), Vec::<String>::new());
    assert_eq!(again.saved, settings.saved);

    let torn = files.get_mut("mill_2/saves/one.save").unwrap();
    torn.bytes.truncate(torn.bytes.len() / 2);
    page(files);
    assert_eq!(saves(&dir).load("one").unwrap().1, store(1));
}
#[test]
fn a_page_that_was_closed_finds_its_key_and_its_seat_again() {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let heard = page(Files::new());
    let saves = saves(Path::new("mill/saves"));
    let place = ([1; 32], [2; 16]);
    let mut before = Memory::new(saves.clone());
    let key = before.own();
    before.hold(Some(place));
    assert!(before.all().is_empty());
    let files = kept(&heard);
    assert_eq!(files.len(), 2);

    let heard = page(files.clone());
    let mut after = Memory::new(saves.clone());
    assert_eq!((after.own(), after.all()), (key, vec![place]));
    after.hold(Some(place));
    after.hold(None);
    assert_eq!(kept(&heard).into_keys().collect::<Vec<_>>(), ["mill/saves/player.key"]);

    let long_ago = files.into_iter().map(|(n, k)| (n, Kept { when: k.when - 90_000, ..k })).collect();
    let heard = page(long_ago);
    assert!(Memory::new(saves).all().is_empty());
    assert_eq!(kept(&heard).len(), 1);
}
