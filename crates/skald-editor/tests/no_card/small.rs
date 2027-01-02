use super::{
    Hand,
    objects::{needed, panel, pick, street},
};
use skald_edit::{ThingId, json};
use skald_editor::{
    egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Rect, TouchPhase, vec2},
    elements::Element,
    log::{Level, Line, Origin},
    play::Mode,
};
use std::{
    collections::{BTreeMap, HashSet},
    time::SystemTime,
};

const SIZES: [([u32; 2], f32); 2] = [([1366, 768], 1.0), ([1920, 1080], 1.5)];
const LAYOUTS: [&str; 2] = ["window.small", "window.reset"];

fn set(h: &mut Hand, (size, scale): ([u32; 2], f32), layout: &str) {
    (h.size, h.scale) = (size, scale);
    h.frames(4);
    h.shell.ed.run(layout);
    h.frames(6);
}
fn open(h: &mut Hand, id: &str) {
    h.shell.ed.show.push(id.into());
    h.frames(6);
}
#[derive(Default)]
struct Cut(BTreeMap<String, String>);
impl Cut {
    fn look(&mut self, h: &Hand, title: &str, what: &str) {
        let (r, all) = (place(h, title), h.shell.elements());
        for (text, at) in h.shell.cut_off() {
            if !r.expand(2.0).contains(at.left_center()) {
                continue;
            }
            let same = |e: &&Element| (e.rect.left() - at.left()).abs() < 1.0 && (e.rect.top() - at.top()).abs() < 1.0;
            let name = all.0.iter().find(same).map_or(text.clone(), |e| format!("{text} {} '{}'", e.kind, e.name));
            let wide = format!("{title}: {name}, {:.0} wide", at.width());
            let place = format!("{what}, x {:.0} to {:.0} at {:?}, {r:?}", at.left(), at.right(), h.size);
            self.0.entry(wide).or_insert(place);
        }
    }
    fn nothing(self) {
        let all: Vec<String> = self.0.iter().map(|(what, place)| format!("{what} ({place})")).collect();
        assert!(all.is_empty(), "{} cut off:\n{}", all.len(), all.join("\n"));
    }
}
fn place(h: &Hand, title: &str) -> Rect {
    let all = panel(h, title);
    let r = all.0.iter().find(|e| e.kind == "panel").unwrap_or_else(|| panic!("{title} is not open")).rect;
    assert!(r.width() > 200.0 && r.height() > 200.0, "{title} takes up {r:?}");
    r
}
fn turn(h: &mut Hand, title: &str, lines: f32) {
    h.events.push(Event::PointerMoved(place(h, title).center()));
    let (unit, delta, phase) = (MouseWheelUnit::Line, vec2(0.0, -lines), TouchPhase::Move);
    let (source, modifiers) = (MouseWheelSource::Wheel, Modifiers::NONE);
    h.events.push(Event::MouseWheel { unit, delta, phase, source, modifiers });
    h.frames(20);
}

#[test]
fn the_inspector_cuts_nothing_off_on_a_small_screen() {
    let mut h = Hand::new();
    let (mut kinds, mut cut) = (HashSet::new(), Cut::default());
    let list = h.shell.ed.docs.list();
    let all: Vec<(ThingId, String)> =
        list.iter().filter(|i| kinds.insert(i.key.clone())).map(|i| (i.id, i.key.clone())).collect();
    for size in SIZES {
        for layout in LAYOUTS {
            set(&mut h, size, layout);
            for (id, name) in &all {
                h.shell.ed.select.only(*id);
                h.frames(4);
                for _ in 0..3 {
                    cut.look(&h, "Inspector", &format!("{name} in {layout}"));
                    turn(&mut h, "Inspector", 12.0);
                }
            }
            let crystal = h.named("crystal").unwrap();
            h.shell.ed.select.only(crystal);
            h.frames(4);
            h.picture(&format!("small_inspector_{}_{}", layout.trim_start_matches("window."), size.1));
        }
    }
    cut.nothing();
}
#[test]
fn every_component_fits_into_a_narrow_inspector() {
    let text = "[[object]]\nname = \"one\"\npos = [-1234.567, 0.125, 8765.432]\n";
    let (_place, mut h) = street("narrow", &[("scenes/street.toml", text)]);
    let one = pick(&mut h, "one");
    let all: Vec<_> = h.shell.ed.docs.p.components.iter().cloned().collect();
    let mut cut = Cut::default();
    for size in SIZES {
        set(&mut h, size, "window.reset");
        for component in &all {
            let steps = h.shell.ed.docs.p.steps().1;
            let add = json!({ "name": component.name, "with": needed(component) });
            assert!(h.shell.ed.act_on("component.add", &[one], add).is_some(), "{}", component.name);
            h.frames(3);
            cut.look(&h, "Inspector", &component.name);
            turn(&mut h, "Inspector", 12.0);
            cut.look(&h, "Inspector", &component.name);
            while h.shell.ed.docs.p.steps().1 > steps {
                h.shell.ed.docs.p.undo();
            }
            h.frames(2);
        }
        turn(&mut h, "Inspector", -100.0);
        for part in ["-1234.567", "0.125", "8765.432"] {
            let r = h.shell.find_text(part).unwrap_or_else(|| panic!("{part} cannot be read at {size:?}"));
            assert!(place(&h, "Inspector").contains_rect(r));
        }
    }
    let before = h.shell.ed.docs.p.value(one, "pos").unwrap();
    h.drag(h.at("8765.432"), vec2(30.0, 0.0));
    let after = h.shell.ed.docs.p.value(one, "pos").unwrap();
    assert!(before[2] != after[2] && before[0] == after[0] && before[1] == after[1], "{after}");
    cut.nothing();
}
#[test]
fn the_other_windows_of_the_small_layout_cut_nothing_off() {
    let mut h = Hand::new();
    let (crystal, pedestal) = (h.named("crystal").unwrap(), h.named("pedestal").unwrap());
    let lines = [
        (Level::Error, "error in scripts/components/a_door_with_a_long_name.luau:112: attempt to index nil with 'pos'"),
        (Level::Warn, "The river has no source"),
        (Level::Info, "Loaded"),
    ];
    for (level, text) in lines {
        let who = Origin::of(text);
        h.shell.ed.log.push(Line { level, text: text.into(), at: SystemTime::now(), times: 1, who });
    }
    h.shell.ed.begin_changes();
    h.shell.ed.play.mode = Mode::Running;
    let p = &mut h.shell.ed.docs.p;
    p.set(crystal, "pos", json!([-1234.567, 0.125, 8765.432])).unwrap();
    p.set(crystal, "glow", json!(3.25)).unwrap();
    p.delete(&[pedestal]).unwrap();
    h.frames(4);
    h.shell.ed.play.mode = Mode::Edit;
    let played = h.shell.ed.docs.p.end_trial();
    h.shell.ed.end_changes(played);
    let mut cut = Cut::default();
    for size in SIZES {
        set(&mut h, size, "window.small");
        cut.look(&h, "Hierarchy", "the scene");
        for id in ["library", "console", "changes", "clips", "environment", "review", "history"] {
            open(&mut h, id);
            cut.look(&h, skald_editor::panel::find(id).unwrap().title, "its contents");
            h.picture(&format!("small_{id}_{}", size.1));
        }
    }
    cut.nothing();
}
#[test]
fn the_files_of_a_narrow_window_are_chosen_from_a_menu() {
    let mut h = Hand::new();
    set(&mut h, ([1000, 700], 1.0), "window.small");
    open(&mut h, "library");
    assert!(!h.sees("Folder of the game"));
    h.click("Everything");
    h.click("Materials");
    assert!(!h.sees("Kinds"), "the menu stays open");
    h.click_at(h.at("Materials"), PointerButton::Primary);
    assert!(h.sees("Kinds") && h.sees("Folder of the game"));
}
