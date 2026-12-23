//! Menüs, Suche nach allem und die Felder aus Tabellen: Was offen ist, bekommt die Tasten.
use super::Hand;
use skald_editor::shell::Found;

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
    h.key("Ctrl+P");
    assert!(h.shell.ed.palette.is_some());
    h.key("Escape");
    assert!(h.shell.ed.palette.is_none());
    assert_eq!(h.shell.ed.select.items(), [it]);
    // Erst jetzt gilt sie der Auswahl
    h.key("Escape");
    assert!(h.shell.ed.select.items().is_empty());
}
#[test]
fn the_search_closes_a_menu_and_a_shortcut_still_works_after_it() {
    let mut h = Hand::new();
    h.click("View");
    assert!(h.sees("Perspective"));
    h.key("Ctrl+P");
    assert!(h.shell.ed.palette.is_some() && !h.sees("Perspective"));
    h.key("Escape");
    h.click("crystal");
    // Ein Befehl bei offenem Menü schließt es und gilt trotzdem
    h.click("View");
    h.key("Ctrl+D");
    assert!(!h.sees("Perspective") && h.named("crystal_2").is_some());
}
#[test]
fn the_search_finds_things_settings_and_the_manual() {
    let mut h = Hand::new();
    h.key("Ctrl+P");
    h.write("light");
    h.picture("suche_light");
    let kinds: Vec<Found> = h.shell.ed.palette.as_ref().unwrap().hits().iter().map(|x| x.kind).collect();
    for k in [Found::Command, Found::Thing, Found::Setting, Found::Manual] {
        assert!(kinds.contains(&k), "no hits of the kind {k:?}");
    }
    h.key("Escape");
    h.key("Ctrl+P");
    h.write("scripts/editor");
    assert!(h.sees("scripts/editor.luau"));
    h.key("Escape");
    // Ein Ding aus der Suche ist danach ausgewählt
    h.key("Ctrl+P");
    h.write("pedestal");
    h.click("pedestal");
    let it = h.named("pedestal").unwrap();
    assert_eq!(h.shell.ed.select.items(), [it]);
}
#[test]
fn contact_with_the_ground_has_real_fields() {
    let mut h = Hand::new();
    h.shell.ed.find_in("environment", "contact.");
    h.frames(8);
    h.picture("kontakt");
    assert!(h.sees("Contact with the ground") && !h.sees("{"));
}
