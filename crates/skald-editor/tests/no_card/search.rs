use super::{
    Hand,
    objects::{panel, street},
};
use skald_editor::{
    egui::{PointerButton, vec2},
    log::{Level, Line, Origin},
    shell::{Found, Palette},
    skald_edit::json,
};

impl Hand {
    pub(super) fn sees(&self, t: &str) -> bool {
        self.shell.find_text(t).is_some()
    }
}

#[test]
fn escape_closes_what_is_open_and_nothing_else() {
    let mut h = Hand::new();
    h.click("crystal");
    let it = h.named("crystal").unwrap();
    for (menu, line) in [("Edit", "Duplicate"), ("View", "Perspective")] {
        h.click(menu);
        assert!(h.sees(line), "{menu} did not open");
        h.key("Escape");
        assert!(!h.sees(line), "Escape did not close {menu}");
        assert_eq!(h.shell.ed.select.items(), [it], "Escape reached the selection");
    }
    h.key("Ctrl+K");
    assert!(h.shell.ed.palette.is_some());
    h.key("Escape");
    assert!(h.shell.ed.palette.is_none());
    assert_eq!(h.shell.ed.select.items(), [it]);
    h.key("Escape");
    assert!(h.shell.ed.select.items().is_empty());
}
#[test]
fn the_search_closes_a_menu_and_a_shortcut_still_works_after_it() {
    let mut h = Hand::new();
    h.click("View");
    assert!(h.sees("Perspective"));
    h.key("Ctrl+K");
    assert!(h.shell.ed.palette.is_some() && !h.sees("Perspective"));
    h.key("Escape");
    h.click("crystal");
    h.click("View");
    h.key("Ctrl+D");
    assert!(!h.sees("Perspective") && h.named("crystal_2").is_some());
}
#[test]
fn a_text_field_keeps_its_keys_until_something_else_is_dragged() {
    let mut h = Hand::new();
    h.click("crystal");
    let it = h.named("crystal").unwrap();
    let field = |h: &Hand| panel(h, "Hierarchy").all("Name, model, tag", Some("field"))[0].clone();
    h.click_at(field(&h).rect.center(), PointerButton::Primary);
    h.write("warm");
    h.key("Ctrl+A");
    assert_eq!(h.shell.ed.select.items(), [it]);
    h.key("Delete");
    assert!(h.named("crystal").is_some() && field(&h).value.unwrap_or_default().is_empty());
    let from = h.at("Glow") + vec2(150.0, 0.0);
    let old = h.shell.ed.docs.p.value(it, "glow");
    h.drag(from, vec2(55.0, 0.0));
    assert_ne!(h.shell.ed.docs.p.value(it, "glow"), old);
    h.key("Ctrl+Z");
    assert_eq!(h.shell.ed.docs.p.value(it, "glow"), old);
}
#[test]
fn the_search_finds_things_settings_and_the_manual() {
    let mut h = Hand::new();
    h.key("Ctrl+K");
    h.write("light");
    h.picture("search_light");
    let kinds: Vec<Found> = h.shell.ed.palette.as_ref().unwrap().hits().iter().map(|x| x.kind).collect();
    for k in [Found::Command, Found::Thing, Found::Setting, Found::Manual] {
        assert!(kinds.contains(&k), "no hits of the kind {k:?}");
    }
    h.key("Escape");
    h.key("Ctrl+K");
    h.write("scripts/editor");
    assert!(h.sees("scripts/editor.luau"));
    h.key("Escape");
    h.key("Ctrl+K");
    h.write("pedestal");
    h.click("pedestal");
    let it = h.named("pedestal").unwrap();
    assert_eq!(h.shell.ed.select.items(), [it]);
}
#[test]
fn many_things_change_together_and_reckon() {
    let mut h = Hand::new();
    let (a, b) = (h.named("crystal").unwrap(), h.named("pedestal").unwrap());
    h.shell.ed.docs.p.set(b, "glow", 2.0.into()).unwrap();
    h.shell.ed.select.set([a, b]);
    h.frames(4);
    let glow = |h: &Hand| [a, b].map(|i| h.shell.ed.docs.p.value(i, "glow").and_then(|v| v.as_f64()).unwrap());
    for (text, want) in [("*2", [1.6, 4.0]), ("+=1", [2.6, 5.0]), ("3->4", [3.0, 4.0]), ("0,5", [0.5, 0.5])] {
        let at = h.at("Glow") + vec2(150.0, 0.0);
        h.click_at(at, PointerButton::Primary);
        h.write(text);
        h.key("Enter");
        assert_eq!(glow(&h), want, "{text}");
    }
    let sum = |h: &Hand| {
        [a, b].map(|i| {
            let pos = h.shell.ed.docs.p.value(i, "pos").unwrap();
            pos.as_array().unwrap().iter().filter_map(|v| v.as_f64()).sum::<f64>()
        })
    };
    let old = sum(&h);
    h.click_at(h.at("Position") + vec2(200.0, 0.0), PointerButton::Primary);
    h.write("+0.25");
    h.key("Enter");
    h.picture("several");
    assert_eq!(sum(&h), old.map(|v| v + 0.25));
}
#[test]
fn a_text_is_found_in_all_files() {
    let mut h = Hand::new();
    let wait = |h: &mut Hand, row: &str| {
        for _ in 0..200 {
            h.frames(1);
            if h.sees(row) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        panic!("'{row}' is not in the list");
    };
    let (it, row) = (h.named("lintel_fallen").unwrap(), "name = \"lintel_fallen\"");
    h.shell.ed.select.only(it);
    h.shell.ed.run("find.name");
    wait(&mut h, row);
    h.shell.ed.select.clear();
    h.click(row);
    assert_eq!(h.shell.ed.select.items(), [it]);
    h.shell.ed.find_in("find", "crystal.yaw");
    wait(&mut h, "crystal.yaw = time.now * 24");
    h.picture("text_search");
    assert!(h.sees("scripts/editor.luau"));
}
#[test]
fn contact_with_the_ground_has_real_fields() {
    let mut h = Hand::new();
    h.shell.ed.find_in("environment", "contact.");
    h.frames(8);
    h.picture("contact");
    assert!(h.sees("Contact with the ground") && !h.sees("{"));
}
#[test]
fn filters_leave_only_what_they_fit() {
    let mut h = Hand::new();
    h.key("Ctrl+K");
    h.write("name:crystal");
    let kinds: Vec<Found> = h.shell.ed.palette.as_ref().unwrap().hits().iter().map(|x| x.kind).collect();
    assert!(kinds.contains(&Found::Thing), "{kinds:?}");
    assert!(!kinds.contains(&Found::Command) && !kinds.contains(&Found::Manual), "{kinds:?}");
    h.write(" kind:nothing_like_this");
    assert!(h.shell.ed.palette.as_ref().unwrap().hits().is_empty());
}
#[test]
fn a_command_can_be_written_with_its_values() {
    let mut h = Hand::new();
    let it = h.named("pedestal").unwrap();
    h.shell.ed.select.only(it);
    h.key("Ctrl+D");
    h.shell.ed.select.only(it);
    h.key("Delete");
    assert!(h.named("pedestal").is_none() && h.named("pedestal_2").is_some());
    h.key("Ctrl+K");
    h.write("edit undo --count 2");
    h.picture("search_command");
    h.key("Enter");
    assert!(h.shell.ed.palette.is_none());
    assert!(h.named("pedestal").is_some() && h.named("pedestal_2").is_none());
    h.key("Ctrl+K");
    h.write("edit undo --often");
    assert!(h.sees("there is no --often"));
    h.key("Enter");
    assert!(h.shell.ed.palette.is_some(), "a command with a mistake does not run");
}
#[test]
fn a_saved_search_comes_back() {
    let mut h = Hand::new();
    h.shell.ed.prefs.searches = vec!["name:crystal".into()];
    h.key("Ctrl+K");
    assert!(h.sees("name:crystal"));
    h.click("name:crystal");
    let hits = h.shell.ed.palette.as_ref().unwrap().hits();
    assert!(hits.iter().any(|x| x.kind == Found::Thing));
}
#[test]
fn the_console_puts_equal_messages_together() {
    let mut h = Hand::new();
    h.shell.ed.show.push("console".into());
    for text in ["The river has no source", "[script] hit", "The river has no source"] {
        let (level, at) = (Level::Warn, std::time::SystemTime::now());
        h.shell.ed.log.push(Line { level, text: text.into(), at, times: 1, who: Origin::of(text) });
    }
    h.frames(4);
    assert_eq!(h.shell.find_texts("The river has no source").len(), 2);
    h.shell.ed.prefs.merge = true;
    h.frames(4);
    assert_eq!(h.shell.find_texts("The river has no source").len(), 1);
    assert!(h.sees("×2"));
    h.picture("console");
}
#[test]
fn the_example_of_a_package_is_shown_but_not_changed() {
    let game = "title = \"Street\"\nstart = \"street\"\n[packages]\nlamps = \"1\"\n";
    let files = [
        ("game.toml", game),
        ("scenes/street.toml", ""),
        ("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n"),
        ("packages/lamps/scenes/demo.toml", "[[object]]\nname = \"post\"\n"),
    ];
    let (_place, mut h) = street("example", &files);
    h.shell.ed.palette = Some(Palette::scenes());
    h.frames(4);
    assert!(h.sees("lamps/demo"));
    h.key("Escape");
    h.shell.ed.docs.open("lamps/demo").unwrap();
    h.frames(6);
    assert!(h.sees("lamps/demo") && h.sees("post"));
    let post = h.shell.ed.docs.p.find("lamps/demo", "post").unwrap();
    assert!(h.shell.ed.edit("Move", |p| p.set(post, "pos", json!([1, 0, 0]))).is_none());
    assert!(!h.shell.ed.docs.p.is_dirty());
    h.shell.ed.docs.open("street").unwrap();
    h.frames(4);
    assert_eq!(h.shell.ed.tabs.open, ["street", "lamps/demo"]);
}
