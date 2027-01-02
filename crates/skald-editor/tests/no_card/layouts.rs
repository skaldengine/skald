use super::Hand;
use skald_editor::egui::{
    Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Rect, TouchPhase, pos2, vec2,
};

const SIZES: [([u32; 2], f32); 3] = [([1366, 768], 1.0), ([1920, 1080], 1.0), ([1920, 1080], 1.5)];
const LAYOUTS: [&str; 3] = ["window.reset", "window.side_by_side", "window.small"];

fn at(size: [u32; 2], scale: f32) -> Hand {
    let mut h = Hand::new();
    (h.size, h.scale) = (size, scale);
    h.frames(6);
    h
}
fn run(h: &mut Hand, id: &str) {
    h.shell.ed.run(id);
    h.frames(6);
}

#[test]
fn every_layout_shows_the_windows_one_always_needs_at_every_size() {
    for (size, scale) in SIZES {
        let mut h = at(size, scale);
        let all = Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0] as f32, size[1] as f32) / scale);
        for id in LAYOUTS {
            run(&mut h, id);
            let it = h.named("crystal").unwrap();
            h.shell.ed.select.set(vec![it]);
            h.frames(3);
            for text in ["Hierarchy", "Scene", "Inspector", "File", "Help"] {
                let r = h.shell.find_text(text).unwrap_or_else(|| panic!("{text} is missing in {id} at {size:?}"));
                assert!(all.contains_rect(r), "{text} leaves the window in {id} at {size:?}");
            }
            h.picture(&format!("layout_{}_{}_{scale}", id.trim_start_matches("window."), size[0]));
        }
    }
}
#[test]
fn a_narrow_window_gets_the_small_layout_by_itself() {
    let mut h = Hand::new();
    assert_eq!(h.shell.ed.prefs.layout, "default");
    h.size = [1366, 768];
    h.frames(6);
    assert_eq!(h.shell.ed.prefs.layout, "small");
    h.size = [1920, 1080];
    h.frames(6);
    assert_eq!(h.shell.ed.prefs.layout, "default");
    run(&mut h, "window.side_by_side");
    h.size = [1366, 768];
    h.frames(6);
    assert_eq!(h.shell.ed.prefs.layout, "side_by_side");
}
#[test]
fn a_window_opened_on_a_small_screen_gets_the_wide_middle() {
    let mut h = at([1366, 768], 1.0);
    h.frames(4);
    assert!(h.sees("Nothing selected"));
    for id in ["scripts", "find"] {
        h.shell.ed.show.push(id.into());
        h.frames(4);
        assert!(h.sees("Nothing selected"), "{id} hides the inspector");
    }
}
#[test]
fn choosing_something_brings_the_inspector_back_to_the_front() {
    const COVER: &str = "No material is open";
    let mut h = at([1366, 768], 1.0);
    let [crystal, pedestal] = ["crystal", "pedestal"].map(|n| h.named(n).unwrap());
    h.shell.ed.show.push("material".into());
    h.frames(6);
    assert!(h.sees(COVER));
    h.shell.ed.select.set(vec![crystal]);
    h.frames(6);
    assert!(!h.sees(COVER) && h.sees("Position"));
    for _ in 0..12 {
        let bar = h.shell.elements().part("Inspector");
        let Some(more) = bar.all("Scroll tabs right", Some("button")).first().map(|e| e.rect.center()) else { break };
        h.click_at(more, PointerButton::Primary);
        h.frames(20);
    }
    h.click("Material");
    assert!(h.sees(COVER));
    h.shell.ed.select.set(vec![pedestal]);
    h.frames(6);
    assert!(h.sees(COVER), "a tab that somebody chose stays");
}
#[test]
fn a_window_fills_the_screen_and_goes_back() {
    let mut h = Hand::new();
    h.click("Hierarchy");
    h.key("Shift+Space");
    assert!(h.sees("Hierarchy") && !h.sees("Inspector"));
    h.key("Shift+Space");
    assert!(h.sees("Hierarchy") && h.sees("Inspector"));
}
#[test]
fn the_object_menu_begins_with_an_empty_object_and_fits_the_smallest_window() {
    let mut h = at([1366, 768], 1.0);
    h.click("Object");
    let [first, second, files, last] =
        ["Empty object", "Empty child", "New file", "Align with the view"].map(|t| h.at(t).y);
    assert!(first < second && second < files && files < last);
    assert!(first < h.at("New model from stock").y && last < 768.0);
    let wide = h.at("Ctrl+Shift+N").x - h.at("Empty object").x;
    assert!(wide < 260.0, "the menu is wider than its texts need");
    assert!(!h.sees("New quest"), "files belong into a menu of their own");
    let files = h.at("New file");
    h.events.push(Event::PointerMoved(files));
    h.frames(30);
    assert!(h.sees("New quest") && h.sees("New sound from stock"));
}
#[test]
fn a_menu_that_is_higher_than_the_window_can_be_scrolled() {
    let mut h = at([1366, 400], 1.0);
    h.click("Window");
    let list = h.at("Layouts") + vec2(0.0, 120.0);
    h.events.push(Event::PointerMoved(list));
    for _ in 0..40 {
        let (unit, delta, phase) = (MouseWheelUnit::Line, vec2(0.0, -3.0), TouchPhase::Move);
        let (source, modifiers) = (MouseWheelSource::Wheel, Modifiers::NONE);
        h.events.push(Event::MouseWheel { unit, delta, phase, source, modifiers });
        h.frames(2);
    }
    assert!(!h.sees("Layouts"));
}
