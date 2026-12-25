use super::Hand;
use skald_editor::egui::{Rect, pos2, vec2};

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
fn a_window_fills_the_screen_and_goes_back() {
    let mut h = Hand::new();
    h.click("Hierarchy");
    h.key("Shift+Space");
    assert!(h.sees("Hierarchy") && !h.sees("Inspector"));
    h.key("Shift+Space");
    assert!(h.sees("Hierarchy") && h.sees("Inspector"));
}
