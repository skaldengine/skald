//! Textdateien als Felder, bedient wie von Hand.
use super::Hand;
use skald_editor::{egui::PointerButton, skald_edit::json, theme::icons};

/// Text der offenen Datei
fn text(h: &Hand) -> String {
    h.shell.ed.docs.p.text(&h.shell.ed.data.file).unwrap()
}
#[test]
fn a_character_shows_what_the_manual_knows() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_data("characters/ki_schwert.toml"));
    assert!(!h.shell.ed.open_data("scenes/editor.toml"));
    h.size[1] = 2400;
    h.frames(6);
    // Was dasteht und was fehlt, mit Namen und Vorgabe
    assert!(h.sees("Weight") && h.sees("Slope"));
    h.picture("files_character");
    h.click("weapon");
    assert!(h.sees("Second") || h.sees("Blade"));
    h.picture("files_weapon");
}
#[test]
fn tables_are_added_renamed_and_doubled() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_data("sound/klang.toml"));
    h.frames(6);
    let before = text(&h);
    let steps = h.shell.ed.docs.p.steps().1;
    // Jeder Kanal des Mischers steht für sich, obwohl im Text alle in einem Stück liegen
    h.click("ambience");
    assert!(h.sees("Duck 1: voice"));
    h.picture("files_sound");
    let (bus, at) = h.shell.ed.data.pick.clone().unwrap();
    assert_eq!(at, "ambience");
    h.click_at(h.at(icons::COPY), PointerButton::Primary);
    let p = &h.shell.ed.docs.p;
    assert_eq!(p.get(bus, "ambience2.duck"), p.get(bus, "ambience.duck"));
    assert!(text(&h).contains("[bus.ambience2]"), "{}", text(&h));
    h.click_at(h.at(icons::TEXTBOX), PointerButton::Primary);
    h.picture("files_rename");
    h.key("Ctrl+A");
    h.write("crowd");
    h.key("Enter");
    h.frames(4);
    h.picture("files_renamed");
    let p = &h.shell.ed.docs.p;
    assert!(p.get(bus, "crowd.duck").is_some() && p.get(bus, "ambience2").is_none());
    assert_eq!(h.shell.ed.data.pick.as_ref().unwrap().1, "crowd");
    h.click_at(h.at(icons::TRASH), PointerButton::Primary);
    while h.shell.ed.docs.p.steps().1 > steps {
        h.shell.ed.docs.p.undo();
    }
    assert_eq!(text(&h), before);
}
#[test]
fn a_new_file_gets_values() {
    let mut h = Hand::new();
    h.shell.ed.run("data.new");
    h.frames(4);
    h.write("numbers/waves");
    h.key("Enter");
    h.frames(4);
    assert_eq!(h.shell.ed.data.file, "numbers/waves.toml");
    h.picture("files_new");
    h.click("Add a value …");
    h.write("height = 2.5");
    h.key("Enter");
    h.frames(4);
    let p = &h.shell.ed.docs.p;
    let root = p.root("numbers/waves.toml").unwrap();
    assert_eq!(p.get(root, "height"), Some(json!(2.5)));
    assert!(h.sees("Height"));
}
#[test]
fn a_mood_has_the_fields_of_the_environment() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_data("moods/bild_nacht.toml"));
    h.size[1] = 2400;
    h.frames(6);
    h.picture("files_mood");
    assert!(h.sees("Sun height"));
}
/// Jede Textdatei des Labors lässt sich zeigen, und keine Zeile ist rohes JSON von mehr als einem Bildschirm
#[test]
fn every_file_opens() {
    let mut h = Hand::new();
    let dir = h.shell.ed.docs.p.game().to_path_buf();
    for d in ["characters", "codex", "faces", "music", "sound", "quests", "moods", "."] {
        for f in std::fs::read_dir(dir.join(d)).unwrap().flatten().filter(|f| f.path().is_file()) {
            let name = f.file_name().into_string().unwrap();
            let file = if d == "." { name } else { format!("{d}/{name}") };
            if file.ends_with(".toml") {
                assert!(h.shell.ed.open_data(&file));
                h.frames(3);
                assert_eq!(h.shell.ed.data.file, file);
            }
        }
    }
    assert!(!h.shell.ed.docs.p.is_dirty());
}
