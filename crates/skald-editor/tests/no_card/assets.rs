use super::Hand;
use skald_editor::assets::{Hit, Order, PAGE, Told};

const SAYS: &str = "Skald asks polyhaven.com only when you";

fn open(h: &mut Hand) {
    h.shell.ed.projects.assets.still = true;
    h.shell.ed.show.push("assets".into());
    h.frames(6);
}
fn asked(h: &Hand) -> String {
    h.shell.ed.projects.assets.asked().unwrap_or_default()
}
fn hit(name: &str, title: &str, kind: &str) -> Hit {
    Hit { name: name.into(), title: title.into(), kind: kind.into(), by: vec!["Mira".into()], ..Hit::default() }
}
fn found(h: &mut Hand) {
    let order = Order::Search { words: "old".into(), kind: "", shown: PAGE, pictures: true };
    let all = vec![hit("bark", "Bark", "surface"), hit("Old_Chair", "Old Chair", "model")];
    let told = Told { found: all, more: 4, ..Told::default() };
    h.shell.ed.projects.assets.found(&order, Ok(told));
    h.frames(6);
}

#[test]
fn nothing_is_asked_before_somebody_searches() {
    let mut h = Hand::new();
    open(&mut h);
    h.at(SAYS);
    assert_eq!(asked(&h), "");
    h.click("old chair");
    h.write("lamp");
    h.key("Enter");
    assert_eq!(asked(&h), "assets search --limit 48 -- lamp");
    h.at("Searching");
    h.picture("assets_empty");
}
#[test]
fn one_click_takes_it_and_a_taken_name_offers_another() {
    let mut h = Hand::new();
    open(&mut h);
    found(&mut h);
    h.at("Old Chair");
    h.at("Show more");
    h.click("Take it");
    assert_eq!(asked(&h), "assets add --size 2k -- Old_Chair");
    h.at("Loading Old Chair");
    h.picture("assets_loading");
    let all = &mut h.shell.ed.projects.assets;
    all.stop();
    let order = Order::Add { hit: hit("Old_Chair", "Old Chair", "model"), size: "2k", name: None };
    let why = "models/old_chair.skraw is already there and is something else. Take another name: \
               skald assets add Old_Chair --name old_chair_2";
    all.ended(order, Err(why.into()));
    h.frames(4);
    h.click("Take it as old_chair_2");
    assert_eq!(asked(&h), "assets add --size 2k --name old_chair_2 -- Old_Chair");
    h.shell.ed.projects.assets.stop();
    h.frames(4);
    h.click("Skies");
    assert_eq!(asked(&h), "assets search --limit 48 --kind sky");
}
