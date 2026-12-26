use super::{
    Hand,
    objects::{panel, pick, street},
};
use skald_edit::{
    Item, Value,
    actions::{Args, Author},
    json,
};
use skald_editor::{Cx, egui::PointerButton, elements::Element, naming, review::Proposal};

pub const LAMP: &str = "[[object]]\nname = \"lamp\"\npos = [1, 0, 0]\nlight.power = 6\n";
pub const SCENE: &str = "scenes/street.toml";

pub fn does(h: &mut Hand, by: &Author, item: Item, key: &str, value: Value) {
    let ed = &mut h.shell.ed;
    let before = ed.docs.p.newest_step();
    let label = format!("Set {key}");
    ed.docs.p.signed(by, |p| p.transact(&label, |p| p.set(item, key, value))).unwrap();
    ed.heed_others(before);
    h.frames(4);
}
pub fn find(h: &Hand, window: &str, kind: &str, name: &str) -> Option<Element> {
    panel(h, window).all(name, Some(kind)).first().map(|e| (*e).clone())
}
fn search(h: &mut Hand, text: &str) {
    let field = find(h, "Hierarchy", "field", "").unwrap().rect.center();
    h.click_at(field, PointerButton::Primary);
    h.key("Ctrl+A");
    h.key("Delete");
    h.write(text);
    h.frames(4);
}

#[test]
fn what_an_agent_changed_carries_its_name_everywhere() {
    let two = format!("{LAMP}\n[[object]]\nname = \"bench\"\n");
    let (_place, mut h) = street("authors", &[(SCENE, &two)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &Author::agent("Claude"), lamp, "light.power", json!(9));

    let row = find(&h, "Hierarchy", "row", "lamp").unwrap();
    assert_eq!(row.by.as_deref(), Some("agent"), "{row}");
    assert_eq!(find(&h, "Hierarchy", "row", "bench").unwrap().by, None);
    let field = find(&h, "Inspector", "text", "Power").unwrap();
    assert_eq!((field.by.as_deref(), field.was.as_deref()), (Some("agent"), Some("6")), "{field}");
    assert_eq!(field.to_string().trim(), "text \"Power\" by agent was \"6\"");
    h.shell.ed.show.push("history".into());
    h.frames(8);
    let step = find(&h, "History", "row", "Set light.power").unwrap();
    assert_eq!(step.by.as_deref(), Some("agent"), "{step}");

    h.shell.ed.show.push("outline".into());
    h.frames(8);
    for (words, lamp, bench) in [
        ("by:agent", true, false),
        ("by:claude", true, false),
        ("by:file", false, false),
        ("is:agent", true, false),
        ("-by:agent", false, true),
    ] {
        search(&mut h, words);
        let seen = ["lamp", "bench"].map(|name| find(&h, "Hierarchy", "row", name).is_some());
        assert_eq!(seen, [lamp, bench], "{words}");
    }
}
#[test]
fn the_mark_goes_with_the_change() {
    let (_place, mut h) = street("marks", &[(SCENE, LAMP)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &Author::agent("Claude"), lamp, "light.power", json!(9));
    let marked = |h: &Hand| find(h, "Hierarchy", "row", "lamp").unwrap().by.is_some();
    assert!(marked(&h));
    h.key("Ctrl+Z");
    assert!(marked(&h) && h.shell.find_text("Nothing of yours to undo").is_some());
    naming::turn(&mut Cx { ed: &mut h.shell.ed, live: None }, false, 1).unwrap();
    h.frames(4);
    assert!(!marked(&h) && h.shell.ed.review.is_empty());
    h.key("Ctrl+Y");
    assert!(marked(&h));
    does(&mut h, &Author::human(), lamp, "pos", json!([2, 0, 0]));
    let of = |h: &Hand, name: &str| find(h, "Inspector", "text", name).unwrap().by;
    assert_eq!((of(&h, "Power").as_deref(), of(&h, "Position")), (Some("agent"), None));
}
pub fn press(h: &mut Hand, window: &str, button: &str) {
    let all = panel(h, window);
    let found = find(h, window, "button", button);
    let at = found.unwrap_or_else(|| panic!("no button '{button}' in\n{all}")).rect.center();
    h.click_at(at, PointerButton::Primary);
    h.frames(4);
}
pub fn shows(h: &mut Hand, panel: &'static str) {
    h.shell.ed.show.push(panel.into());
    h.frames(8);
}
pub fn warmer() -> Author {
    Author::agent("Claude").within("Warmer lamps")
}

#[test]
fn single_values_are_accepted_and_rejected() {
    let (_place, mut h) = street("values", &[(SCENE, LAMP)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &warmer(), lamp, "light.power", json!(9));
    does(&mut h, &warmer(), lamp, "light.range", json!(12));
    does(&mut h, &Author::human(), lamp, "pos", json!([2, 0, 0]));
    shows(&mut h, "review");
    assert!(find(&h, "Review", "text", "Warmer lamps").is_some(), "{}", panel(&h, "Review"));
    press(&mut h, "Review", "Reject light.range");
    let get = |h: &Hand, key: &str| h.shell.ed.docs.p.get(lamp, key);
    assert_eq!((get(&h, "light.range"), get(&h, "light.power")), (None, Some(json!(9))));
    assert_eq!((get(&h, "pos"), h.shell.ed.review.len()), (Some(json!([2, 0, 0])), 1));

    shows(&mut h, "inspector");
    assert_eq!(find(&h, "Inspector", "text", "Power").unwrap().was.as_deref(), Some("6"));
    press(&mut h, "Inspector", "Accept light.power");
    assert!(h.shell.ed.review.is_empty());
    assert_eq!((get(&h, "light.power"), find(&h, "Inspector", "text", "Power").unwrap().by), (Some(json!(9)), None));
}
#[test]
fn a_task_goes_back_as_a_whole_and_leaves_alone_what_came_after_it() {
    let two = format!("{LAMP}\n[[object]]\nname = \"bench\"\npos = [0, 0, 0]\n");
    let (_place, mut h) = street("task", &[(SCENE, &two)]);
    let [bench, lamp] = ["bench", "lamp"].map(|name| pick(&mut h, name));
    does(&mut h, &warmer(), lamp, "light.power", json!(9));
    does(&mut h, &warmer(), lamp, "pos", json!([3, 0, 0]));
    does(&mut h, &warmer(), bench, "pos", json!([4, 0, 0]));
    does(&mut h, &Author::agent("Claude"), bench, "rot", json!([90, 0, 0]));
    does(&mut h, &Author::human(), lamp, "pos", json!([5, 0, 0]));
    assert_eq!(h.shell.ed.review.tasks().len(), 2);
    shows(&mut h, "review");
    press(&mut h, "Review", "Reject Warmer lamps");
    let get = |h: &Hand, item: Item, key: &str| h.shell.ed.docs.p.get(item, key);
    assert_eq!((get(&h, lamp, "light.power"), get(&h, lamp, "pos")), (Some(json!(6)), Some(json!([5, 0, 0]))));
    assert_eq!((get(&h, bench, "pos"), get(&h, bench, "rot")), (Some(json!([0, 0, 0])), Some(json!([90, 0, 0]))));
    assert!(h.shell.find_text("Left alone").is_some());
    assert_eq!(h.shell.ed.review.len(), 1);
    h.key("Ctrl+Z");
    assert_eq!((get(&h, lamp, "light.power"), get(&h, bench, "pos")), (Some(json!(9)), Some(json!([4, 0, 0]))));
}
#[test]
fn without_a_review_the_history_takes_back() {
    let (_place, mut h) = street("off", &[(SCENE, LAMP)]);
    let lamp = pick(&mut h, "lamp");
    does(&mut h, &warmer(), lamp, "light.power", json!(9));
    shows(&mut h, "review");
    press(&mut h, "Review", "Off");
    let state = |h: &Hand| (h.shell.ed.review.ways.is_off(), h.shell.ed.review.len());
    assert_eq!(state(&h), (true, 0));
    assert!(find(&h, "Review", "text", "1 open change now counts").is_some(), "{}", panel(&h, "Review"));
    press(&mut h, "Review", "Bring the list back");
    assert_eq!(state(&h), (false, 1));

    h.shell.ed.run("review.off");
    h.frames(4);
    does(&mut h, &warmer(), lamp, "light.range", json!(12));
    assert_eq!((state(&h), find(&h, "Hierarchy", "row", "lamp").unwrap().by), ((true, 0), None));
    search(&mut h, "by:claude");
    assert!(find(&h, "Hierarchy", "row", "lamp").is_some());
    shows(&mut h, "history");
    let step = find(&h, "History", "row", "Set light.power").unwrap();
    assert_eq!(step.by.as_deref(), Some("agent"));
    h.click_at(step.rect.center(), PointerButton::Secondary);
    h.click("Take back");
    h.frames(4);
    let get = |key: &str| h.shell.ed.docs.p.get(lamp, key);
    assert_eq!((get("light.power"), get("light.range")), (Some(json!(6)), Some(json!(12))));
    h.shell.ed.run("review.after");
    h.frames(4);
    assert_eq!(state(&h), (false, 0));
}
#[test]
fn what_a_human_hung_onto_an_object_of_an_agent_can_stay() {
    let (_place, mut h) = street("hung", &[(SCENE, LAMP)]);
    let mut add = |by: &Author, with: Value| {
        let ed = &mut h.shell.ed;
        let before = ed.docs.p.newest_step();
        ed.docs.p.signed(by, |p| p.act("object.add", &Args::from(with))).unwrap();
        ed.heed_others(before);
    };
    add(&warmer(), json!({"scene": SCENE, "name": "car", "with": {"pos": [5, 0, 0]}}));
    add(&Author::human(), json!({"scene": SCENE, "name": "flag", "parent": "car", "with": {"pos": [0, 2, 0]}}));
    h.frames(4);
    let is = |h: &Hand, path: &str| h.shell.ed.docs.p.objects(SCENE).unwrap().at(path).is_some();
    assert!(is(&h, "car/flag"));
    h.shell.ed.run("review.back");
    h.frames(4);
    assert!(is(&h, "car"));
    h.click("Move them up");
    assert!(is(&h, "flag") && !is(&h, "car") && h.shell.ed.review.is_empty());
    let flag = pick(&mut h, "flag");
    let pos = h.shell.ed.docs.p.get(flag, "pos").unwrap();
    let pos: Vec<f64> = pos.as_array().unwrap().iter().filter_map(Value::as_f64).collect();
    assert_eq!(pos, [5.0, 2.0, 0.0]);
    h.key("Ctrl+Z");
    assert!(is(&h, "car/flag"));
}
pub fn asks(h: &mut Hand, by: &Author, name: &str, with: Value) -> String {
    let (ed, args) = (&mut h.shell.ed, Args::from(with));
    let answer = ed.docs.p.rehearse(&[], name, &args).unwrap();
    let large = answer.deleted() > 0;
    let new = Proposal::new(by.clone(), name, args, answer.undo.unwrap_or_default(), answer.changed, large);
    let id = ed.review.proposals.add(new);
    h.frames(4);
    id
}
pub fn state(h: &Hand, id: &str) -> Value {
    h.shell.ed.review.proposals.tell(id).unwrap()["state"].clone()
}

#[test]
fn a_proposal_is_answered_as_a_whole_or_without_one_value() {
    let (_place, mut h) = street("proposal", &[(SCENE, LAMP)]);
    h.shell.ed.run("review.ask");
    h.frames(4);
    assert!(h.shell.ed.review.ways.asks());
    let with = json!({"what": "lamp", "scene": SCENE, "with": {"pos": [3, 0, 0], "light.power": 9}});
    let first = asks(&mut h, &warmer(), "object.set", with);
    let away = json!({"what": "lamp", "scene": SCENE, "key": "active", "value": false});
    let second = asks(&mut h, &warmer(), "object.set", away);
    assert_eq!(find(&h, "Hierarchy", "row", "lamp").unwrap().by.as_deref(), Some("agent"));
    shows(&mut h, "review");
    press(&mut h, "Review", "Leave out lamp light.power");
    press(&mut h, "Review", "Accept p1");
    press(&mut h, "Review", "Reject p2");
    assert_eq!((first.as_str(), second.as_str()), ("p1", "p2"));
    let due = h.shell.ed.review.proposals.due();
    assert_eq!((due.len(), &due[0].leave), (1, &vec![("lamp".to_string(), "light.power".to_string())]));
    assert_eq!((state(&h, "p2"), h.shell.ed.review.waits()), (json!("rejected"), 0));
    h.shell.ed.review.proposals.done(1);
    h.frames(4);
    assert_eq!(find(&h, "Hierarchy", "row", "lamp").unwrap().by, None);
}
#[test]
fn a_large_deletion_asks_above_the_scene_whatever_the_way() {
    let (_place, mut h) = street("large", &[(SCENE, LAMP)]);
    h.shell.ed.run("review.off");
    h.frames(4);
    let delete = json!({"what": "lamp", "scene": SCENE});
    for (button, waiting) in [("Refuse", "rejected"), ("Delete", "running")] {
        let id = asks(&mut h, &warmer(), "object.delete", delete.clone());
        assert!(h.shell.find_text("Claude wants to").is_some());
        h.click(button);
        assert_eq!(state(&h, &id), json!(waiting));
        assert!(h.shell.find_text("Claude wants to").is_none());
    }
    assert_eq!(h.shell.ed.review.proposals.due().len(), 1);
}
#[test]
fn nothing_that_waits_is_lost_when_the_review_goes_off() {
    let (_place, mut h) = street("switch", &[(SCENE, LAMP)]);
    h.shell.ed.run("review.ask");
    h.frames(4);
    let set = |v: i32| json!({"what": "lamp", "scene": SCENE, "key": "light.power", "value": v});
    asks(&mut h, &warmer(), "object.set", set(9));
    h.shell.ed.run("review.off");
    h.frames(4);
    h.click("Do not switch off");
    assert!(h.shell.ed.review.ways.asks() && state(&h, "p1") == "waiting");
    h.shell.ed.run("review.off");
    h.frames(4);
    h.click("Drop");
    assert!(h.shell.ed.review.ways.is_off() && state(&h, "p1") == "rejected");
}
#[test]
fn deletions_are_counted_by_task() {
    let (_place, mut h) = street("counted", &[(SCENE, LAMP)]);
    let ed = &mut h.shell.ed;
    let before = ed.docs.p.newest_step();
    let args = Args::from(json!({"what": "lamp", "scene": SCENE}));
    ed.docs.p.signed(&warmer(), |p| p.act("object.delete", &args)).unwrap();
    ed.heed_others(before);
    assert_eq!((ed.review.deleted(&warmer()), ed.review.deleted(&Author::agent("Claude"))), (1, 0));
}
